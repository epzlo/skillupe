#!/usr/bin/env python3
"""Testes unitarios da categorizacao deterministica v2 (Etapa 3A)."""
import unittest

import classifier as cl


class TestClassifierV2(unittest.TestCase):
    def test_stopwords_alone_never_assign_security_or_other_category(self):
        # Termos genericos de agente/skill/workflow/claude/ai NAO podem decidir categoria
        res = cl.classify_catalog_item(
            name="awesome-claude-agent-workflow",
            description="A general AI agent skill helper for Claude Code, Codex and Antigravity automation.",
            path="skills/awesome-claude-agent-workflow/SKILL.md",
            frontmatter={"tags": ["agent", "skills", "workflow", "ai", "claude-code"]},
            repo_topics=["agent-skills", "claude-skills", "ai-agents", "codex", "automation"],
        )
        self.assertEqual(res["domain_category"], "uncategorized")
        self.assertEqual(res["classification_confidence"], 0.0)
        self.assertNotEqual(res["domain_category"], "security")

    def test_security_requires_specific_security_evidence(self):
        res = cl.classify_catalog_item(
            name="owasp-xss-audit",
            description="Audits web apps for OWASP Top 10 vulnerabilities, XSS, CSRF and SQL injection.",
            path="skills/security/owasp-xss-audit/SKILL.md",
            repo_topics=["agent-skills", "security"],
        )
        self.assertEqual(res["domain_category"], "security")
        self.assertGreaterEqual(res["classification_confidence"], 0.70)
        self.assertTrue(any("owasp" in ev or "xss" in ev for ev in res["classification_evidence"]))

    def test_fixture_filter_blocks_fixtures_without_blocking_legitimate_testing_skills(self):
        self.assertTrue(cl.is_test_fixture_path("tests/fixtures/mods/bad-modules/.claude-plugin/plugin.json"))
        self.assertTrue(cl.is_test_fixture_path("packages/core/__fixtures__/sample/SKILL.md"))
        self.assertTrue(cl.is_test_fixture_path("testdata/fake-skill/SKILL.md"))
        # Skills legitimas que falam sobre testes NAO podem ser filtradas!
        self.assertFalse(cl.is_test_fixture_path("skills/test-driven-development/SKILL.md"))
        self.assertFalse(cl.is_test_fixture_path("plugins/testing/playwright-e2e/SKILL.md"))
        self.assertFalse(cl.is_test_fixture_path("testing/unit-tests/SKILL.md"))

    def test_item_without_description_uses_name_and_path_or_uncategorized(self):
        # Com nome/caminho especifico -> classifica
        res1 = cl.classify_catalog_item(
            name="postgres-migrations",
            description="",
            path="skills/database/postgres-migrations/SKILL.md",
        )
        self.assertEqual(res1["domain_category"], "database")
        # Sem descricao e nome opaco -> vai para uncategorized sem inventar
        res2 = cl.classify_catalog_item(
            name="famas",
            description="",
            path="SKILL.md",
        )
        self.assertEqual(res2["domain_category"], "uncategorized")
        self.assertEqual(res2["classification_confidence"], 0.0)

    def test_multilingual_pt_br_and_en_us(self):
        res_pt = cl.classify_catalog_item(
            name="revisao-acessibilidade",
            description="Auditoria de acessibilidade WCAG e revisao de interface para leitores de tela.",
            path="skills/revisao-acessibilidade/SKILL.md",
        )
        self.assertEqual(res_pt["domain_category"], "testing-qa")
        self.assertIn("qa-a11y-debug", res_pt["subcategories"])

        res_pt_db = cl.classify_catalog_item(
            name="modelagem-banco-de-dados",
            description="Otimizacao de consultas SQL em banco de dados relacional PostgreSQL.",
            path="skills/banco/SKILL.md",
        )
        self.assertEqual(res_pt_db["domain_category"], "database")

    def test_multiple_categories_detected(self):
        res = cl.classify_catalog_item(
            name="nextjs-postgres-prisma",
            description="Full-stack Next.js and React frontend connected to PostgreSQL database with Prisma migrations.",
            path="skills/nextjs-postgres-prisma/SKILL.md",
        )
        self.assertIn(res["domain_category"], ("frontend", "database"))
        self.assertTrue(len(res["secondary_categories"]) >= 1)
        all_cats = {res["domain_category"], *res["secondary_categories"]}
        self.assertTrue({"frontend", "database"}.issubset(all_cats))

    def test_manual_override_takes_precedence(self):
        res = cl.classify_catalog_item(
            name="clean-user-facing-text",
            description="Removes invisible Unicode watermarks and improves security of text.",
            path="skills/clean-user-facing-text/SKILL.md",
            repo="guillaumemeyer/watermarks-remover",
        )
        self.assertEqual(res["domain_category"], "documentation")
        self.assertEqual(res["classification_source"], "manual_override")
        self.assertEqual(res["classification_confidence"], 1.0)
        self.assertTrue(any("Override manual" in ev for ev in res["classification_evidence"]))

    def test_cli_tool_path_segment_does_not_force_backend_api(self):
        res_shodan = cl.classify_catalog_item(
            name="shodan-reconnaissance",
            description="Search for exposed devices on the internet using Shodan.",
            path="cli-tool/components/skills/security/shodan-reconnaissance/SKILL.md",
        )
        self.assertEqual(res_shodan["domain_category"], "security")

        res_feeds = cl.classify_catalog_item(
            name="data-feeds",
            description="Extract structured data from 40+ websites.",
            path="cli-tool/components/skills/data/data-feeds/SKILL.md",
        )
        self.assertNotEqual(res_feeds["domain_category"], "backend-api")

    def test_helm_chart_never_triggers_data_analytics(self):
        res = cl.classify_catalog_item(
            name="helm-chart-scaffolding",
            description="Design, organize, and manage Helm charts for templating and packaging Kubernetes applications.",
            path="plugins/kubernetes/skills/helm-chart-scaffolding/SKILL.md",
        )
        self.assertEqual(res["domain_category"], "devops-cloud")
        self.assertNotIn("data-analytics", res["secondary_categories"])

    def test_compatibility_badges_require_evidence(self):
        # Plugin exclusivo do Claude Code NAO pode receber TODOS
        c_pl = cl.infer_cli_compatibility(
            item_type="plugin",
            path="plugins/x/.claude-plugin/plugin.json",
            frontmatter={"name": "my-plugin"},
            repo_topics=["claude-code"],
            description="Claude Code plugin.",
        )
        self.assertEqual(c_pl["compat_badges"], ["CLAUDE"])
        self.assertNotIn("TODOS", c_pl["compat_badges"])

        # Conector MCP aberto recebe TODOS com evidencia do protocolo MCP
        c_mcp = cl.infer_cli_compatibility(
            item_type="connector",
            path="mcp.json",
            frontmatter={"name": "io.github.org/mcp-srv"},
            repo_topics=["mcp"],
            description="MCP server",
            data_origin="mcp_registry_verified",
        )
        self.assertEqual(c_mcp["compat_badges"], ["TODOS"])
        self.assertTrue(any("mcp" in e for e in c_mcp["compat_evidence"]))

        # Skill em caminho exclusivo .codex/ recebe apenas CODEX
        c_codex = cl.infer_cli_compatibility(
            item_type="skill",
            path=".codex/skills/my-skill/SKILL.md",
            frontmatter={"name": "my-skill"},
            repo_topics=[],
            description="Codex skill",
        )
        self.assertEqual(c_codex["compat_badges"], ["CODEX"])

        # Skill SKILL.md apenas com evidencia de Claude NAO pode ser promovida para TODOS
        c_claude_only = cl.infer_cli_compatibility(
            item_type="skill",
            path="skills/deploy/SKILL.md",
            frontmatter={"name": "deploy"},
            repo_topics=["agent-skills", "claude-code"],
            description="Deploy helper for Claude Code",
        )
        self.assertEqual(c_claude_only["compat_badges"], ["CLAUDE"])
        self.assertNotIn("TODOS", c_claude_only["compat_badges"])

        # Skill SKILL.md sem evidencia de nenhum CLI especifico vai para GENERICO (nunca TODOS)
        c_open_only = cl.infer_cli_compatibility(
            item_type="skill",
            path="skills/notes/SKILL.md",
            frontmatter={"name": "notes"},
            repo_topics=["agent-skills"],
            description="Organize markdown notes",
        )
        self.assertEqual(c_open_only["compat_badges"], ["GENÉRICO"])
        self.assertLess(c_open_only["compat_confidence"], 0.70)

        # Skill SKILL.md com evidencia explicita dos 3 CLIs recebe TODOS
        c_all3 = cl.infer_cli_compatibility(
            item_type="skill",
            path="skills/audit/SKILL.md",
            frontmatter={"name": "audit"},
            repo_topics=["claude-code", "codex", "antigravity"],
            description="Works across Claude Code, Codex and Antigravity",
        )
        self.assertEqual(c_all3["compat_badges"], ["TODOS"])
        self.assertGreaterEqual(c_all3["compat_confidence"], 0.85)

    def test_metadata_summary_for_missing_description(self):
        pt, en, from_meta = cl.build_metadata_summary({
            "item_type": "skill",
            "repo": "owner/repo",
            "path": "skills/foo/SKILL.md",
            "license": "MIT",
            "tags": ["sql", "postgres"],
            "frontmatter": {"name": "foo"},
            "description": "",
        })
        self.assertTrue(from_meta)
        self.assertIn("owner/repo", pt)
        self.assertIn("MIT", en)

    def test_v21_real_patterns_and_honest_uncategorized(self):
        # 1. Juridico alemao -> productivity-business (business-finance-legal)
        r_law = cl.classify_catalog_item(
            name="juristischer-argumentationskern",
            description="Prueft Sachverhalt, Beweislast, Fristen und Rechtsweg fuer Fachanwalt.",
            path="fachanwalt-insolvenz-sanierungsrecht/SKILL.md",
        )
        self.assertEqual(r_law["domain_category"], "productivity-business")

        # 2. Edicao de imagem GIMP/Blender -> design-ui
        r_gimp = cl.classify_catalog_item(
            name="gimp-perspective-clone",
            description="Adjust sampling scale in GIMP for photo-editing and retouching.",
            path="skills/image/gimp/en/perspective-clone/SKILL.md",
        )
        self.assertEqual(r_gimp["domain_category"], "design-ui")

        # 3. CI/CD CircleCI / ArgoCD -> devops-cloud
        r_ci = cl.classify_catalog_item(
            name="circleci-orb-validator",
            description="Validate CircleCI pipelines and ArgoCD manifests.",
            path="skills/circleci/SKILL.md",
        )
        self.assertEqual(r_ci["domain_category"], "devops-cloud")

        # 4. Escrita/WPS Office CJK -> documentation
        r_doc = cl.classify_catalog_item(
            name="wps-office-writer-macro-recorder",
            description="录制可重复的文字操作，文档写作与排版宏。",
            path="skills/office/wps-office/zh-CN/writer-macro-recorder/SKILL.md",
        )
        self.assertEqual(r_doc["domain_category"], "documentation")

        # 5. Benchmark sintetico sem evidencia real DEVE continuar em uncategorized
        r_synth = cl.classify_catalog_item(
            name="MX-mx02-h11",
            description="Provisional Skill: Form Core with Joint Shaping.",
            path="skills/14b skill/skillpyramid/boolean/MX02/pyramid/L0/h11/SKILL.md",
        )
        self.assertEqual(r_synth["domain_category"], "uncategorized")

        # 6. Item domestico fora de software DEVE continuar em uncategorized
        r_home = cl.classify_catalog_item(
            name="hm-furniture-wobble",
            description="Fix or do wobbly furniture at home safely.",
            path="skills/hm-furniture-wobble/SKILL.md",
        )
        self.assertEqual(r_home["domain_category"], "uncategorized")


if __name__ == "__main__":
    unittest.main()
