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


if __name__ == "__main__":
    unittest.main()
