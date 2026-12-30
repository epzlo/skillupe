#!/usr/bin/env python3
"""
Pipeline de traducao offline en->pt para descricoes do catalogo Skillupe.
Usa CTranslate2 + SentencePiece diretamente sobre o pacote Argos en->pt
(sem Stanza/Torch e sem argostranslate.translate), com:
  - cache persistente por SHA-256 do texto original fora do repositorio;
  - preservacao de codigo inline, URLs, comandos (/cmd, $cmd), caminhos e siglas/nomes proprios;
  - substituicao explicita do marcador de espaco SentencePiece (\u2581) na decodificacao;
  - fallback honesto preservando o original em ingles quando o modelo nao esta instalado.
"""
import argparse
import datetime
import gzip
import hashlib
import json
import os
import re
import sys
import time
from typing import Callable


def _log(msg: str) -> None:
    ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    print(f"[{ts}] [translator] {msg}", file=sys.stderr, flush=True)

DEFAULT_MODEL_DIR = "/var/lib/skillupe/.local/share/argos-translate/packages/translate-en_pt-1_9"
DEFAULT_CACHE_FILE = os.path.expanduser("~/.cache/skillupe/translation_cache_en_pt.json")
SP_SPACE = "\u2581"

# Preserva codigo inline, URLs, caminhos de arquivo, comandos e siglas/nomes proprios
PROTECT_PATTERNS = [
    re.compile(r"`[^`]+`"),
    re.compile(r"https?://[^\s)\]>]+"),
    re.compile(r"(?<![A-Za-z0-9_])(?:/[a-z][a-z0-9_-]{1,32}|\$[a-z][a-z0-9_-]{1,32})\b"),
    re.compile(r"\b(?:SKILL\.md|README\.md|plugin\.json|mcp\.json|Cargo\.toml|package\.json|\.agents/skills)\b"),
    re.compile(
        r"\b(?:Claude Code|Antigravity|Codex|Skillupe|GitHub|Supabase|PostgreSQL|Kubernetes|"
        r"TypeScript|JavaScript|Playwright|AppImage|Wayland|GraphQL|Tailwind|Next\.js|"
        r"OpenAI|Anthropic|Google|Docker|Python|Tauri|Linux|React|Redis|Helm|Rust|"
        r"CI/CD|OAuth2?|NoSQL|WCAG|OWASP|ARIA|JSON|YAML|HTML|CSS|gRPC|REST|LLMs?|CLIs?|APIs?|MCP|SQL|JWT|SEO|UX|UI|QA|SSH|TLS|SSL)\b"
    ),
]

PT_HINT_RE = re.compile(r"(?:ção|ções|ã|õ|ê|Resumo por metadados:|\b(?:para|com|sem|sobre|através|usando|gerenciar|criar|validar)\b)", re.IGNORECASE)


def text_sha256(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def looks_already_portuguese(text: str) -> bool:
    s = (text or "").strip()
    if not s:
        return True
    if s.startswith("Resumo por metadados:"):
        return True
    hits = PT_HINT_RE.findall(s)
    return len(hits) >= 2


def protect_tokens(text: str) -> tuple[str, list[tuple[str, str]]]:
    """Substitui termos protegidos por placeholders estaveis (ZXQ0ZXQ, ZXQ1ZXQ...) antes da traducao."""
    replacements: list[tuple[str, str]] = []
    out = text
    for rx in PROTECT_PATTERNS:
        def _sub(m):
            tok = m.group(0)
            ph = f"ZXQ{len(replacements)}ZXQ"
            replacements.append((ph, tok))
            return ph
        out = rx.sub(_sub, out)
    return out, replacements


def restore_tokens(text: str, replacements: list[tuple[str, str]]) -> str:
    out = text
    for ph, tok in replacements:
        # CTranslate2 pode inserir espacos ou alterar caixa em volta do placeholder
        out = re.sub(re.escape(ph), lambda _m, t=tok: t, out, flags=re.IGNORECASE)
    out = re.sub(r"\s+([,.;:!?])", r"\1", out)
    out = re.sub(r"\s{2,}", " ", out).strip()
    return out


def decode_sp_tokens(tokens: list[str]) -> str:
    """Decodifica tokens SentencePiece substituindo o marcador \u2581 por espaco."""
    joined = "".join(tokens).replace(SP_SPACE, " ")
    return re.sub(r"\s{2,}", " ", joined).strip()


class TranslationCache:
    def __init__(self, path: str | None = None):
        self.path = path
        self.data: dict[str, str] = {}
        self.dirty = False
        if path and os.path.isfile(path):
            try:
                with open(path, "r", encoding="utf-8") as f:
                    loaded = json.load(f)
                    if isinstance(loaded, dict):
                        self.data = {str(k): str(v) for k, v in loaded.items()}
            except Exception:
                self.data = {}

    def get(self, src_text: str) -> str | None:
        val = self.data.get(text_sha256(src_text))
        if val and "ZXQ" in val.upper():
            return None
        return val

    def put(self, src_text: str, translated: str) -> None:
        self.data[text_sha256(src_text)] = translated
        self.dirty = True

    def save(self) -> None:
        if not self.path or not self.dirty:
            return
        os.makedirs(os.path.dirname(os.path.abspath(self.path)), exist_ok=True)
        tmp = self.path + ".tmp"
        with open(tmp, "w", encoding="utf-8") as f:
            json.dump(self.data, f, ensure_ascii=False, indent=2, sort_keys=True)
        os.replace(tmp, self.path)
        self.dirty = False


class ArgosDirectTranslator:
    """Tradutor direto CTranslate2 + SentencePiece sem Stanza/Torch."""

    def __init__(self, model_dir: str = DEFAULT_MODEL_DIR, inter_threads: int = 1, intra_threads: int = 1):
        self.model_dir = model_dir
        self.available = False
        self.unavailable_reason = ""
        self._translator = None
        self._sp = None
        self._load(inter_threads, intra_threads)

    def _load(self, inter_threads: int, intra_threads: int) -> None:
        ct2_dir = os.path.join(self.model_dir, "model")
        sp_path = os.path.join(self.model_dir, "sentencepiece.model")
        if not (os.path.isdir(ct2_dir) and os.path.isfile(sp_path)):
            self.unavailable_reason = f"Pacote Argos en->pt ausente em {self.model_dir}"
            return
        try:
            import ctranslate2  # type: ignore
            import sentencepiece as spm  # type: ignore
        except Exception as e:
            self.unavailable_reason = f"Dependencias ctranslate2/sentencepiece indisponiveis: {e}"
            return
        self._translator = ctranslate2.Translator(
            ct2_dir,
            device="cpu",
            inter_threads=max(1, inter_threads),
            intra_threads=max(1, intra_threads),
        )
        self._sp = spm.SentencePieceProcessor()
        self._sp.load(sp_path)
        self.available = True

    def translate_batch(self, texts: list[str], beam_size: int = 2) -> list[str]:
        if not self.available or not texts:
            return list(texts)
        encoded = [self._sp.encode(t, out_type=str) for t in texts]
        results = self._translator.translate_batch(encoded, beam_size=beam_size, max_decoding_length=256)
        return [decode_sp_tokens(r.hypotheses[0]) if r.hypotheses else orig for r, orig in zip(results, texts)]


def translate_items_en_to_pt(
    items: list[dict],
    cache: TranslationCache,
    translate_fn: Callable[[list[str]], list[str]] | None = None,
    batch_size: int = 32,
    max_new: int = 0,
    max_seconds: float = 0.0,
    checkpoint_every: int = 128,
    verbose: bool = False,
) -> dict:
    """
    Traduz short_desc_en -> short_desc_pt usando cache por hash e translate_fn em lote.
    Preserva short_desc_en intacto. Suporta teto por rodada (max_new), orcamento suave de
    tempo (max_seconds) e checkpoint atomico periodico no cache (checkpoint_every).
    Sem translate_fn ou ao atingir teto/erro, faz fallback honesto sem perder progresso.
    """
    t0 = time.monotonic()
    stats = {
        "total": len(items),
        "cache_hits": 0,
        "translated_new": 0,
        "already_pt": 0,
        "fallback_en": 0,
        "deferred_budget": 0,
        "checkpoints_saved": 0,
        "batch_errors": 0,
        "elapsed_sec": 0.0,
    }
    pending: list[tuple[dict, str, str, list[tuple[str, str]]]] = []

    for it in items:
        en_raw = str(it.get("short_desc_en") or it.get("description") or "").strip()
        pt_raw = str(it.get("short_desc_pt") or "").strip()
        if en_raw:
            it["short_desc_en"] = en_raw
        if not en_raw:
            stats["already_pt"] += 1
            continue
        if looks_already_portuguese(pt_raw) and pt_raw != en_raw:
            stats["already_pt"] += 1
            it["translation_status"] = it.get("translation_status") or "native_pt"
            continue
        if looks_already_portuguese(en_raw):
            stats["already_pt"] += 1
            it["short_desc_pt"] = en_raw
            it["translation_status"] = "native_pt"
            continue

        cached = cache.get(en_raw)
        if cached:
            it["short_desc_pt"] = cached
            it["translation_status"] = "translated_ct2_en_pt"
            stats["cache_hits"] += 1
            continue

        if translate_fn is None:
            it["short_desc_pt"] = pt_raw or en_raw
            it["translation_status"] = "fallback_original_en"
            stats["fallback_en"] += 1
            continue

        protected, repls = protect_tokens(en_raw)
        pending.append((it, en_raw, protected, repls))

    if pending and translate_fn is not None:
        # Agrupa itens por texto protegido unico para evitar retraducao e permitir checkpoint por lote
        uniq_order: list[str] = []
        uniq_groups: dict[str, list[tuple[dict, str, list[tuple[str, str]]]]] = {}
        for it, orig_en, prot, repls in pending:
            if prot not in uniq_groups:
                uniq_order.append(prot)
                uniq_groups[prot] = []
            uniq_groups[prot].append((it, orig_en, repls))

        eff_batch = max(1, batch_size)
        total_uniq = len(uniq_order)
        target_uniq = min(total_uniq, max_new) if max_new > 0 else total_uniq
        if verbose:
            _log(
                f"inicio: total={len(items)} cache_hits={stats['cache_hits']} already_pt={stats['already_pt']} "
                f"pendentes_unicos={total_uniq} alvo_rodada={target_uniq} batch={eff_batch} max_sec={max_seconds}"
            )

        processed_uniq = 0
        since_ckpt = 0
        stopped_reason = ""
        total_batches = (target_uniq + eff_batch - 1) // eff_batch

        for b_idx, start in enumerate(range(0, target_uniq, eff_batch), start=1):
            if max_seconds > 0 and (time.monotonic() - t0) >= max_seconds:
                stopped_reason = f"orcamento_tempo ({max_seconds}s)"
                break
            chunk = uniq_order[start:min(start + eff_batch, target_uniq)]
            try:
                translated_chunk = translate_fn(chunk)
                if len(translated_chunk) != len(chunk):
                    raise RuntimeError(f"Tamanho inesperado no lote: esperado {len(chunk)}, obtido {len(translated_chunk)}")
            except Exception as exc:
                stats["batch_errors"] += 1
                stopped_reason = f"erro_lote ({exc})"
                if verbose:
                    _log(f"erro no lote {b_idx}/{total_batches}: {exc}; salvando cache e aplicando fallback no restante.")
                break

            for prot, raw_pt in zip(chunk, translated_chunk):
                for it, orig_en, repls in uniq_groups[prot]:
                    final_pt = restore_tokens(raw_pt, repls) or orig_en
                    if "ZXQ" in final_pt.upper():
                        it["short_desc_pt"] = orig_en[:220]
                        it["translation_status"] = "fallback_original_en"
                        stats["fallback_en"] += 1
                    else:
                        it["short_desc_pt"] = final_pt[:220]
                        it["translation_status"] = "translated_ct2_en_pt"
                        cache.put(orig_en, it["short_desc_pt"])
                        stats["translated_new"] += 1

            processed_uniq += len(chunk)
            since_ckpt += len(chunk)
            if checkpoint_every > 0 and since_ckpt >= checkpoint_every:
                cache.save()
                stats["checkpoints_saved"] += 1
                since_ckpt = 0
            if verbose and (b_idx == 1 or b_idx % 5 == 0 or b_idx == total_batches):
                _log(
                    f"lote {b_idx}/{total_batches} unicos={processed_uniq}/{target_uniq} "
                    f"novos={stats['translated_new']} ckpts={stats['checkpoints_saved']} "
                    f"elapsed={time.monotonic() - t0:.1f}s"
                )

        # Salva o que ja foi traduzido antes de aplicar fallback nos pendentes nao processados
        if cache.dirty:
            cache.save()
            stats["checkpoints_saved"] += 1

        # Aplica fallback honesto nos itens adiados por teto/tempo/erro
        for prot in uniq_order[processed_uniq:]:
            for it, orig_en, _repls in uniq_groups[prot]:
                it["short_desc_pt"] = orig_en[:220]
                it["translation_status"] = "fallback_original_en"
                stats["fallback_en"] += 1
                stats["deferred_budget"] += 1

        if verbose:
            _log(
                f"fim: novos={stats['translated_new']} cache_hits={stats['cache_hits']} "
                f"adiados={stats['deferred_budget']} fallback={stats['fallback_en']} "
                f"motivo_parada={stopped_reason or 'concluido'} elapsed={time.monotonic() - t0:.1f}s"
            )

    stats["elapsed_sec"] = round(time.monotonic() - t0, 2)
    return stats


def _atomic_write_text(path: str, content: str) -> None:
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(content)
    os.replace(tmp, path)


def translate_snapshot_dir(
    snapshot_dir: str,
    model_dir: str = DEFAULT_MODEL_DIR,
    cache_file: str = DEFAULT_CACHE_FILE,
    batch_size: int = 16,
    inter_threads: int = 1,
    intra_threads: int = 1,
    max_new: int = 0,
    max_seconds: float = 0.0,
    checkpoint_every: int = 128,
    verbose: bool = True,
) -> dict:
    man_path = os.path.join(snapshot_dir, "manifest.json")
    with open(man_path, "r", encoding="utf-8") as f:
        man = json.load(f)
    cat_path = os.path.join(snapshot_dir, man.get("catalog_file", "catalog.jsonl.gz"))
    rows = []
    with gzip.open(cat_path, "rt", encoding="utf-8") as gz:
        for ln in gz:
            if ln.strip():
                rows.append(json.loads(ln))

    cache = TranslationCache(cache_file)
    tr = ArgosDirectTranslator(
        model_dir=model_dir,
        inter_threads=inter_threads,
        intra_threads=intra_threads,
    )
    if verbose and not tr.available:
        _log(f"modelo indisponivel ({tr.unavailable_reason}); usando apenas cache + fallback honesto.")
    stats = translate_items_en_to_pt(
        rows,
        cache=cache,
        translate_fn=tr.translate_batch if tr.available else None,
        batch_size=batch_size,
        max_new=max_new,
        max_seconds=max_seconds,
        checkpoint_every=checkpoint_every,
        verbose=verbose,
    )
    cache.save()

    # Escrita atomica para nunca corromper o snapshot em caso de interrupcao ou OOM
    cat_tmp = cat_path + ".tmp"
    with gzip.open(cat_tmp, "wt", encoding="utf-8") as gz:
        for r in rows:
            gz.write(json.dumps(r, ensure_ascii=False) + "\n")
    os.replace(cat_tmp, cat_path)

    with open(cat_path, "rb") as fh:
        cat_sha = hashlib.sha256(fh.read()).hexdigest()
    man["sha256"] = cat_sha
    man["translation_meta"] = {
        "engine": "ctranslate2+sentencepiece" if tr.available else "fallback_only",
        "model_available": tr.available,
        "unavailable_reason": tr.unavailable_reason or None,
        "stats": stats,
    }
    _atomic_write_text(man_path, json.dumps(man, ensure_ascii=False, indent=2) + "\n")
    with open(man_path, "rb") as fh:
        man_sha = hashlib.sha256(fh.read()).hexdigest()
    _atomic_write_text(
        os.path.join(snapshot_dir, "SHA256SUMS"),
        f"{cat_sha}  {os.path.basename(cat_path)}\n{man_sha}  manifest.json\n",
    )

    return {"snapshot_dir": snapshot_dir, "sha256": cat_sha, "model_available": tr.available, "stats": stats}


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--snapshot-dir", required=True)
    ap.add_argument("--model-dir", default=DEFAULT_MODEL_DIR)
    ap.add_argument("--cache-file", default=DEFAULT_CACHE_FILE)
    ap.add_argument("--batch-size", type=int, default=16)
    ap.add_argument("--inter-threads", type=int, default=1)
    ap.add_argument("--intra-threads", type=int, default=1)
    ap.add_argument("--max-new", type=int, default=0, help="Teto de descricoes unicas novas por rodada (0 = ilimitado)")
    ap.add_argument("--max-seconds", type=float, default=0.0, help="Orcamento suave em segundos (0 = ilimitado)")
    ap.add_argument("--checkpoint-every", type=int, default=128, help="Salva cache atomicamente a cada N textos novos")
    ap.add_argument("--quiet", action="store_true")
    args = ap.parse_args()
    out = translate_snapshot_dir(
        args.snapshot_dir,
        args.model_dir,
        args.cache_file,
        batch_size=args.batch_size,
        inter_threads=args.inter_threads,
        intra_threads=args.intra_threads,
        max_new=args.max_new,
        max_seconds=args.max_seconds,
        checkpoint_every=args.checkpoint_every,
        verbose=not args.quiet,
    )
    print(json.dumps(out, ensure_ascii=False, indent=2), flush=True)
