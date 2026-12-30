import os
import tempfile
import unittest

import translator as tr


class TestCatalogTranslator(unittest.TestCase):
    def test_protect_and_restore_preserves_code_commands_and_acronyms(self):
        src = "Audit `SKILL.md` in Claude Code using /review and MCP API over HTTPS at https://example.com/docs."
        prot, repls = tr.protect_tokens(src)
        self.assertNotIn("SKILL.md", prot)
        self.assertNotIn("Claude Code", prot)
        self.assertNotIn("/review", prot)
        self.assertNotIn("https://example.com/docs", prot)
        # Simula saida traduzida mantendo placeholders
        fake_pt = prot.replace("Audit", "Audite").replace("using", "usando").replace("over", "via")
        restored = tr.restore_tokens(fake_pt, repls)
        self.assertIn("`SKILL.md`", restored)
        self.assertIn("Claude Code", restored)
        self.assertIn("/review", restored)
        self.assertIn("MCP", restored)
        self.assertIn("https://example.com/docs", restored)

    def test_decode_sentencepiece_space_marker(self):
        toks = ["\u2581Cria", "\u2581pacotes", "\u2581de", "\u2581skills", "."]
        self.assertEqual(tr.decode_sp_tokens(toks), "Cria pacotes de skills.")

    def test_cache_by_sha256_and_honest_fallback(self):
        with tempfile.TemporaryDirectory() as td:
            cpath = os.path.join(td, "cache.json")
            cache = tr.TranslationCache(cpath)
            calls = []

            def fake_batch(batch):
                calls.append(list(batch))
                return [s.replace("Build", "Construa") for s in batch]

            items = [
                {"id": "1", "short_desc_en": "Build React apps with MCP.", "short_desc_pt": "Build React apps with MCP."},
                {"id": "2", "short_desc_en": "Build React apps with MCP.", "short_desc_pt": "Build React apps with MCP."},
            ]
            st1 = tr.translate_items_en_to_pt(items, cache=cache, translate_fn=fake_batch)
            cache.save()
            self.assertEqual(len(calls), 1)
            self.assertEqual(len(calls[0]), 1)  # deduplicado no lote
            self.assertIn("Construa", items[0]["short_desc_pt"])
            self.assertIn("React", items[0]["short_desc_pt"])
            self.assertIn("MCP", items[0]["short_desc_pt"])
            self.assertEqual(items[0]["short_desc_en"], "Build React apps with MCP.")
            self.assertEqual(st1["translated_new"], 2)

            # Segunda passada usa cache sem chamar o tradutor
            cache2 = tr.TranslationCache(cpath)
            items2 = [{"id": "3", "short_desc_en": "Build React apps with MCP.", "short_desc_pt": "Build React apps with MCP."}]
            st2 = tr.translate_items_en_to_pt(items2, cache=cache2, translate_fn=None)
            self.assertEqual(st2["cache_hits"], 1)
            self.assertIn("Construa", items2[0]["short_desc_pt"])

            # Item novo sem modelo faz fallback honesto
            items3 = [{"id": "4", "short_desc_en": "Inspect Kubernetes pods.", "short_desc_pt": "Inspect Kubernetes pods."}]
            st3 = tr.translate_items_en_to_pt(items3, cache=cache2, translate_fn=None)
            self.assertEqual(st3["fallback_en"], 1)
            self.assertEqual(items3[0]["translation_status"], "fallback_original_en")
            self.assertEqual(items3[0]["short_desc_pt"], "Inspect Kubernetes pods.")

    def test_budget_max_new_checkpoint_and_batch_error_recovery(self):
        with tempfile.TemporaryDirectory() as td:
            cpath = os.path.join(td, "cache.json")
            cache = tr.TranslationCache(cpath)
            calls = []

            def flaky_batch(batch):
                calls.append(list(batch))
                if len(calls) == 2:
                    raise RuntimeError("simulado OOM no lote 2")
                return [s.replace("Check", "Verifique") for s in batch]

            items = [
                {"id": f"i{i}", "short_desc_en": f"Check container {i} safely.", "short_desc_pt": f"Check container {i} safely."}
                for i in range(6)
            ]
            # Lote 1 traduz 2 itens e salva checkpoint; lote 2 falha -> itens restantes viram fallback honesto sem perder lote 1
            st = tr.translate_items_en_to_pt(
                items,
                cache=cache,
                translate_fn=flaky_batch,
                batch_size=2,
                checkpoint_every=2,
            )
            self.assertEqual(st["translated_new"], 2)
            self.assertEqual(st["batch_errors"], 1)
            self.assertEqual(st["deferred_budget"], 4)
            self.assertGreaterEqual(st["checkpoints_saved"], 1)
            self.assertTrue(os.path.isfile(cpath))

            # Retomada com max_new=2 reaproveita 2 do cache, traduz 2 novos e adia 2 com fallback
            cache2 = tr.TranslationCache(cpath)
            items2 = [
                {"id": f"i{i}", "short_desc_en": f"Check container {i} safely.", "short_desc_pt": f"Check container {i} safely."}
                for i in range(6)
            ]
            st2 = tr.translate_items_en_to_pt(
                items2,
                cache=cache2,
                translate_fn=lambda b: [s.replace("Check", "Verifique") for s in b],
                batch_size=2,
                max_new=2,
                checkpoint_every=2,
            )
            self.assertEqual(st2["cache_hits"], 2)
            self.assertEqual(st2["translated_new"], 2)
            self.assertEqual(st2["deferred_budget"], 2)


if __name__ == "__main__":
    unittest.main()
