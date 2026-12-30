#!/usr/bin/env python3
"""Testes offline do ingestor/exporter Supabase e validacao estatica das migracoes SQL + RLS."""
import gzip
import hashlib
import json
import os
import re
import tempfile
import unittest

import supabase_sync as ss


class FakeSupabaseClient:
    def __init__(self, pages=None):
        self.upserts = []
        self.pages = pages or []

    def upsert_batch(self, table: str, rows: list[dict], on_conflict: str | None = None) -> int:
        ss.assert_public_safe_payload(rows)
        self.upserts.append((table, len(rows), on_conflict))
        return len(rows)

    def fetch_page(self, view_or_table: str, limit: int = 500, offset: int = 0, extra_qs: str = "") -> list[dict]:
        return self.pages[offset : offset + limit]


class TestSupabaseSyncAndRls(unittest.TestCase):
    def test_privacy_guard_blocks_home_paths_and_tokens(self):
        with self.assertRaises(ValueError):
            ss.assert_public_safe_payload({"path": "/home/alice/secret/SKILL.md"})
        with self.assertRaises(ValueError):
            ss.assert_public_safe_payload({"note": "ghp_1234567890abcdefghij"})
        with self.assertRaises(ValueError):
            ss.assert_public_safe_payload({"note": "Segundo Cérebro privado"})
        # Payload publico limpo deve passar
        ss.assert_public_safe_payload({"repo": "mattpocock/skills", "name": "domain-modeling"})

    def test_push_batches_and_export_with_sha256(self):
        with tempfile.TemporaryDirectory() as tmp:
            cat_gz = os.path.join(tmp, "catalog.jsonl.gz")
            entries = [
                {
                    "id": f"snap-{i}", "item_type": "skill", "tab": "skills", "data_origin": "real_github_verified",
                    "name": f"skill-{i}", "creator": "org", "repo": "org/repo", "repo_url": "https://github.com/org/repo",
                    "path": f"s{i}/SKILL.md", "description": "Valid public skill description.",
                    "short_desc_pt": "Desc PT", "short_desc_en": "Desc EN",
                    "domain_category": "backend-api", "cli_compat": ["claude", "codex"], "compat_badges": ["CLAUDE", "CODEX"],
                    "compat_evidence": ["format:agentskills.io"], "compat_confidence": 0.85,
                    "risk_flags": ["curl"] if i == 0 else [], "quarantine_required": i == 0,
                    "score": {"composite": 80.0, "available_weight": 0.6, "total_weight": 1.0, "missing_signals_count": 1, "note": "ok", "components": []},
                    "collected_at": "2026-12-29", "content_sha256": f"hash{i}",
                }
                for i in range(5)
            ]
            with gzip.open(cat_gz, "wt", encoding="utf-8") as gz:
                for e in entries:
                    gz.write(json.dumps(e) + "\n")
            with open(os.path.join(tmp, "manifest.json"), "w", encoding="utf-8") as f:
                json.dump({"catalog_file": "catalog.jsonl.gz"}, f)

            fake = FakeSupabaseClient(pages=entries)
            res = ss.push_snapshot_to_supabase(tmp, fake, batch_size=2)
            self.assertEqual(res["upserted"]["items"], 5)
            self.assertEqual(res["upserted"]["compat"], 10)
            self.assertEqual(res["upserted"]["risks"], 1)

            exp_dir = os.path.join(tmp, "export")
            exp = ss.export_snapshot_from_supabase(exp_dir, fake, page_size=2)
            self.assertEqual(exp["exported_items"], 5)
            with open(os.path.join(exp_dir, "catalog.jsonl.gz"), "rb") as fh:
                self.assertEqual(hashlib.sha256(fh.read()).hexdigest(), exp["sha256"])

    def test_sql_migrations_enable_rls_on_every_table_and_block_anon_writes(self):
        repo_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
        with open(os.path.join(repo_root, "supabase/migrations/202612290001_catalog_schema.sql"), encoding="utf-8") as fh:
            schema_sql = fh.read()
        with open(os.path.join(repo_root, "supabase/migrations/202612290002_rls_policies.sql"), encoding="utf-8") as fh:
            rls_sql = fh.read()

        tables = re.findall(r"create table if not exists public\.([a-z0-9_]+)", schema_sql)
        self.assertGreaterEqual(len(tables), 11)
        for tbl in tables:
            self.assertIn(f"alter table public.{tbl} enable row level security;", rls_sql)
            self.assertIn(f'on public.{tbl}\n  for select to anon, authenticated using (true);', rls_sql)
        # Garante que nenhuma politica de escrita e concedida a anon/authenticated
        self.assertNotRegex(rls_sql, r"for\s+(insert|update|delete|all)\s+to\s+anon")
        self.assertIn("revoke insert, update, delete, truncate on all tables in schema public from anon, authenticated;", rls_sql)

    def test_push_checkpoint_resume_after_mid_failure_and_export_max_pages(self):
        with tempfile.TemporaryDirectory() as tmp:
            cat_gz = os.path.join(tmp, "catalog.jsonl.gz")
            entries = [
                {
                    "id": f"ck-{i}", "item_type": "skill", "tab": "skills", "data_origin": "real_github_verified",
                    "name": f"skill-{i}", "creator": "org", "repo": "org/repo", "repo_url": "https://github.com/org/repo",
                    "path": f"s{i}/SKILL.md", "description": "Valid public skill.",
                    "short_desc_pt": "Desc PT", "short_desc_en": "Desc EN",
                    "domain_category": "backend-api", "cli_compat": ["claude"], "compat_badges": ["CLAUDE"],
                    "risk_flags": [], "quarantine_required": False,
                    "score": {"composite": 75.0, "available_weight": 0.6, "total_weight": 1.0, "missing_signals_count": 1, "note": "ok", "components": []},
                    "collected_at": "2026-12-29", "content_sha256": f"h{i}",
                }
                for i in range(6)
            ]
            with gzip.open(cat_gz, "wt", encoding="utf-8") as gz:
                for e in entries:
                    gz.write(json.dumps(e) + "\n")
            with open(cat_gz, "rb") as fh:
                sha = hashlib.sha256(fh.read()).hexdigest()
            with open(os.path.join(tmp, "manifest.json"), "w", encoding="utf-8") as f:
                json.dump({"catalog_file": "catalog.jsonl.gz", "sha256": sha}, f)

            ckpt = os.path.join(tmp, "push-checkpoint.json")

            class FlakyPushClient(FakeSupabaseClient):
                def __init__(self):
                    super().__init__(pages=entries)
                    self.item_batches = 0

                def upsert_batch(self, table, rows, on_conflict=None):
                    if table == "catalog_items":
                        self.item_batches += 1
                        if self.item_batches == 2:
                            raise RuntimeError("simulado HTTP 503 no lote 2")
                    return super().upsert_batch(table, rows, on_conflict)

            flaky = FlakyPushClient()
            with self.assertRaises(RuntimeError):
                ss.push_snapshot_to_supabase(tmp, flaky, batch_size=2, checkpoint_file=ckpt, verbose=False)
            # Lote 1 (2 itens) foi salvo no checkpoint
            self.assertTrue(os.path.isfile(ckpt))
            with open(ckpt, encoding="utf-8") as f:
                ck_data = json.load(f)
            self.assertEqual(ck_data["committed_items"], 2)

            # Retomada pula os 2 primeiros e envia apenas os 4 restantes, removendo checkpoint ao concluir
            ok_client = FakeSupabaseClient(pages=entries)
            res = ss.push_snapshot_to_supabase(tmp, ok_client, batch_size=2, checkpoint_file=ckpt, verbose=False)
            self.assertEqual(res["resumed_from"], 2)
            self.assertEqual(res["upserted"]["items"], 4)
            self.assertFalse(os.path.exists(ckpt))

            # Trava max_pages protege contra loop infinito no export
            with self.assertRaises(RuntimeError):
                ss.export_snapshot_from_supabase(os.path.join(tmp, "exp_fail"), ok_client, page_size=2, max_pages=2, verbose=False)

    def test_rest_client_bounded_retry_and_no_retry_on_401(self):
        import urllib.error
        from unittest import mock

        cli = ss.SupabaseRestClient("https://example.supabase.co", "sb_publishable_test", timeout_sec=5, max_retries=2, backoff_base_sec=0.0)

        # HTTP 401 falha imediatamente sem retry
        with mock.patch("urllib.request.urlopen", side_effect=urllib.error.HTTPError("https://x", 401, "Unauthorized", {}, None)) as m_open:
            with self.assertRaises(RuntimeError):
                cli.fetch_page("public_catalog_feed")
            self.assertEqual(m_open.call_count, 1)

        # HTTP 503 tenta 1 + max_retries (total 3) e depois falha limpo (nunca loop infinito)
        with mock.patch("urllib.request.urlopen", side_effect=urllib.error.HTTPError("https://x", 503, "Unavailable", {}, None)) as m_open:
            with self.assertRaises(RuntimeError):
                cli.fetch_page("public_catalog_feed")
            self.assertEqual(m_open.call_count, 3)


if __name__ == "__main__":
    unittest.main()
