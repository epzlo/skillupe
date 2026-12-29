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
import gzip
import hashlib
import json
import os
import re
from typing import Callable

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

    def __init__(self, model_dir: str = DEFAULT_MODEL_DIR, inter_threads: int = 2):
        self.model_dir = model_dir
        self.available = False
        self.unavailable_reason = ""
        self._translator = None
        self._sp = None
        self._load(inter_threads)

    def _load(self, inter_threads: int) -> None:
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
        self._translator = ctranslate2.Translator(ct2_dir, device="cpu", inter_threads=inter_threads)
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
    batch_size: int = 64,
) -> dict:
    """
    Traduz short_desc_en -> short_desc_pt usando cache por hash e translate_fn em lote.
    Preserva short_desc_en intacto. Sem translate_fn, faz fallback honesto sem inventar texto.
    """
    stats = {
        "total": len(items),
        "cache_hits": 0,
        "translated_new": 0,
        "already_pt": 0,
        "fallback_en": 0,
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
        # Deduplica textos identicos antes de enviar ao tradutor
        uniq_protected: list[str] = []
        uniq_idx: dict[str, int] = {}
        for _it, _orig, prot, _repls in pending:
            if prot not in uniq_idx:
                uniq_idx[prot] = len(uniq_protected)
                uniq_protected.append(prot)

        translated_uniq: list[str] = []
        for i in range(0, len(uniq_protected), batch_size):
            chunk = uniq_protected[i:i + batch_size]
            translated_uniq.extend(translate_fn(chunk))

        for it, orig_en, prot, repls in pending:
            raw_pt = translated_uniq[uniq_idx[prot]]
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

    return stats


def translate_snapshot_dir(
    snapshot_dir: str,
    model_dir: str = DEFAULT_MODEL_DIR,
    cache_file: str = DEFAULT_CACHE_FILE,
    batch_size: int = 64,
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
    tr = ArgosDirectTranslator(model_dir=model_dir)
    stats = translate_items_en_to_pt(
        rows,
        cache=cache,
        translate_fn=tr.translate_batch if tr.available else None,
        batch_size=batch_size,
    )
    cache.save()

    with gzip.open(cat_path, "wt", encoding="utf-8") as gz:
        for r in rows:
            gz.write(json.dumps(r, ensure_ascii=False) + "\n")

    with open(cat_path, "rb") as fh:
        cat_sha = hashlib.sha256(fh.read()).hexdigest()
    man["sha256"] = cat_sha
    man["translation_meta"] = {
        "engine": "ctranslate2+sentencepiece" if tr.available else "fallback_only",
        "model_available": tr.available,
        "unavailable_reason": tr.unavailable_reason or None,
        "stats": stats,
    }
    with open(man_path, "w", encoding="utf-8") as f:
        json.dump(man, f, ensure_ascii=False, indent=2)
        f.write("\n")
    with open(man_path, "rb") as fh:
        man_sha = hashlib.sha256(fh.read()).hexdigest()
    with open(os.path.join(snapshot_dir, "SHA256SUMS"), "w", encoding="utf-8") as f:
        f.write(f"{cat_sha}  {os.path.basename(cat_path)}\n{man_sha}  manifest.json\n")

    return {"snapshot_dir": snapshot_dir, "sha256": cat_sha, "model_available": tr.available, "stats": stats}


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--snapshot-dir", required=True)
    ap.add_argument("--model-dir", default=DEFAULT_MODEL_DIR)
    ap.add_argument("--cache-file", default=DEFAULT_CACHE_FILE)
    ap.add_argument("--batch-size", type=int, default=64)
    args = ap.parse_args()
    out = translate_snapshot_dir(args.snapshot_dir, args.model_dir, args.cache_file, args.batch_size)
    print(json.dumps(out, ensure_ascii=False, indent=2))
