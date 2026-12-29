"""Verify the generated standalone Chriz Challenge Mode package and WeiDU 249 install/uninstall."""

from __future__ import annotations

import hashlib
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RUN_FILES = ("CBRIRN.lua", "CBRRUN.lua", "CBRRUN.menu", "CBRCRT.lua", "CBRCRT.menu")
sys.path.insert(0, str(ROOT / "tools"))

import build_standalone_challenge_mode as builder  # noqa: E402


def _has_sources(reb: Path, mod: Path) -> bool:
    return (reb / "setup-chriz-bg-rebalance.tp2").is_file() and (
        mod / "chriz-bg-modpack" / "languages" / "english" / "setup.tra"
    ).is_file()


def _resolve_source_dirs() -> tuple[Path, Path] | None:
    env_reb = os.environ.get("CCM_REBALANCE_DIR")
    env_mod = os.environ.get("CCM_MODPACK_DIR")
    if env_reb and env_mod:
        reb = Path(env_reb)
        mod = Path(env_mod)
        return (reb, mod) if _has_sources(reb, mod) else None
    sibling_reb = ROOT.parent / "chriz-bg-rebalance"
    sibling_mod = ROOT.parent / "chriz-bg-modpack"
    if _has_sources(sibling_reb, sibling_mod):
        return sibling_reb, sibling_mod
    return None


def _resolve_weidu() -> Path | None:
    env = os.environ.get("WEIDU") or os.environ.get("WEIDU_BIN")
    if env and Path(env).is_file():
        return Path(env)
    found = shutil.which("weidu") or shutil.which("weidu.exe")
    return Path(found) if found else None


def _make_synthetic_eet_game(game_dir: Path) -> None:
    """Create a minimal EET + EEex synthetic game directory for WeiDU 249 smoke tests."""
    (game_dir / "override").mkdir(parents=True, exist_ok=True)
    (game_dir / "lang" / "en_US").mkdir(parents=True, exist_ok=True)
    (game_dir / "chitin.key").write_bytes(b"KEY V1  " + b"\x00" * 16)
    (game_dir / "bg2ee.lua").write_bytes(b"-- bg2ee marker\n")
    (game_dir / "baldur.exe").write_bytes(b"MZ" + b"\x00" * 64)
    (game_dir / "override" / "EET.flag").write_bytes(b"")
    (game_dir / "override" / "M___EEex.lua").write_bytes(b"-- EEex marker\n")
    (game_dir / "override" / "SPELL.IDS").write_text("IDS V1.0\n2401 WIZARD_CONFUSION\n", encoding="utf-8")
    (game_dir / "override" / "SPLSTATE.IDS").write_text("IDS V1.0\n1 CHAOTIC_COMMANDS\n", encoding="utf-8")
    (game_dir / "override" / "MISSILE.IDS").write_text("IDS V1.0\n1 Arrow\n", encoding="utf-8")
    (game_dir / "override" / "PROJECTL.IDS").write_text("IDS V1.0\n1 ARROW\n", encoding="utf-8")
    (game_dir / "override" / "STATDESC.2DA").write_text(
        "2DA V1.0\n-1\nDESCRIPTION BAM_FILE\n", encoding="utf-8"
    )
    (game_dir / "override" / "ENGINEST.2DA").write_text(
        "2DA V1.0\n****\nSTRREF_GUI_HELP_PICK_POCKETS 1\n", encoding="utf-8"
    )
    dummy_itm = bytearray(0x72)
    dummy_itm[0:8] = b"ITM V1  "
    struct.pack_into("<I", dummy_itm, 0x64, 0x72)
    struct.pack_into("<I", dummy_itm, 0x6A, 0x72)
    (game_dir / "override" / "CCMDUMMY.ITM").write_bytes(bytes(dummy_itm))
    dummy_sto = bytearray(0x9C)
    dummy_sto[0:8] = b"STORV1.0"
    struct.pack_into("<IIII", dummy_sto, 0x2C, 0x9C, 0, 0x9C, 0)
    struct.pack_into("<II", dummy_sto, 0x4C, 0x9C, 0)
    struct.pack_into("<I", dummy_sto, 0x70, 0x9C)
    (game_dir / "override" / "CCMDUMMY.STO").write_bytes(bytes(dummy_sto))
    dummy_are = bytearray(0x11C)
    dummy_are[0:8] = b"AREAV1.0"
    struct.pack_into("<I", dummy_are, 0x70, 0x11C)
    struct.pack_into("<I", dummy_are, 0x78, 0x11C)
    (game_dir / "override" / "CCMDUMMY.ARE").write_bytes(bytes(dummy_are))
    dummy_cre = bytearray(0x2D4)
    dummy_cre[0:8] = b"CRE V1.0"
    for off in (0x2A0, 0x2A8, 0x2B0, 0x2B8, 0x2BC, 0x2C4):
        struct.pack_into("<I", dummy_cre, off, 0x2D4)
    (game_dir / "override" / "CCMDUMMY.CRE").write_bytes(bytes(dummy_cre))
    (game_dir / "override" / "FL01T1.BCS").write_bytes(b"SC\nSC\n")
    header = bytearray(18)
    header[0:8] = b"TLK V1  "
    struct.pack_into("<HII", header, 8, 0, 1, 18 + 26)
    entry = bytearray(26)
    (game_dir / "lang" / "en_US" / "dialog.tlk").write_bytes(bytes(header + entry))


class TestStandaloneChallengeMode(unittest.TestCase):
    def test_build_standalone_contract_and_zip(self) -> None:
        sources = _resolve_source_dirs()
        if sources is None:
            self.skipTest("CCM_REBALANCE_DIR / CCM_MODPACK_DIR source checkouts unavailable")
        reb, mod = sources
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "pkg"
            result = builder.build_package(reb, mod, out, "0.1.0")

            self.assertTrue(all(not p.name.endswith("HANDOFF.md") for p in out.iterdir()))
            self.assertEqual(result["zip"].name, "chriz-challenge-mode-v0.1.0.zip")
            self.assertEqual(result["sha256"].name, "chriz-challenge-mode-v0.1.0.zip.sha256")
            expected_digest = hashlib.sha256(result["zip"].read_bytes()).hexdigest().lower()
            self.assertEqual(
                result["sha256"].read_text(encoding="utf-8"),
                f"{expected_digest}  chriz-challenge-mode-v0.1.0.zip\n",
            )

            tp2_text = result["tp2"].read_text(encoding="utf-8")
            self.assertNotIn("READLN", tp2_text)

            begins = re.findall(
                r"^BEGIN\s+@(\d+)\s+DESIGNATED\s+(\d+)(?:\s+SUBCOMPONENT\s+@(\d+))?\s+GROUP\s+@(\d+)\s+LABEL\s+~([^~]+)~",
                tp2_text,
                flags=re.MULTILINE,
            )
            self.assertEqual(len(begins), 20, f"Expected 20 labeled components, found {len(begins)}")
            labels = [b[4] for b in begins]
            self.assertEqual(len(set(labels)), len(labels))
            self.assertTrue(all(lbl.startswith("ccm_") for lbl in labels))
            self.assertEqual([int(b[1]) for b in begins], [c.designated for c in builder.COMPONENTS])

            for p in result["mod_dir"].rglob("*"):
                if p.is_file() and p.suffix.lower() in {".tpa", ".lua", ".menu", ".baf", ".tra"}:
                    body = p.read_text(encoding="utf-8")
                    self.assertNotIn("chriz-bg-rebalance/", body, f"Stale rebalance path in {p}")
                    self.assertNotIn("chriz-bg-modpack/", body, f"Stale modpack path in {p}")
            self.assertNotIn("chriz-bg-rebalance/", tp2_text)
            self.assertNotIn("chriz-bg-modpack/", tp2_text)

            all_tpa_texts = [tp2_text] + [
                p.read_text(encoding="utf-8") for p in result["mod_dir"].rglob("*.tpa")
            ]
            for txt in all_tpa_texts:
                for match in re.finditer(r"~chriz_challenge_mode/([A-Za-z0-9_./-]+)~", txt):
                    rel = match.group(1)
                    if "%" in rel:
                        continue
                    self.assertTrue(
                        (result["mod_dir"] / rel).exists(),
                        f"Missing staged asset referenced in TP2/TPA: {rel}",
                    )

            tra_entries = builder.parse_tra_entries(
                (result["mod_dir"] / "languages" / "english" / "setup.tra").read_text(encoding="utf-8")
            )
            for txt in all_tpa_texts:
                for match in re.finditer(r"(?<![A-Za-z0-9_])@(\d+)\b", txt):
                    self.assertIn(int(match.group(1)), tra_entries, f"Missing TRA key @{match.group(1)}")

            ini_text = result["ini"].read_text(encoding="utf-8")
            self.assertIn("LabelType = GloballyUnique", ini_text)
            self.assertIn("Name = Chriz Challenge Mode", ini_text)

            with zipfile.ZipFile(result["zip"], "r") as zf:
                names = set(zf.namelist())
            self.assertIn("setup-chriz_challenge_mode.tp2", names)
            self.assertIn("README.md", names)
            self.assertIn("chriz_challenge_mode/chriz_challenge_mode.ini", names)
            self.assertIn("chriz_challenge_mode/languages/english/setup.tra", names)
            self.assertIn("chriz_challenge_mode/campaign-xp/m_cbmbnk.lua", names)
            for name in RUN_FILES:
                self.assertIn(f"chriz_challenge_mode/lua/{name}", names)
            runtime = (result["mod_dir"] / "lib" / "challenge_mode_runtime.tpa").read_text(encoding="utf-8")
            self.assertIn("MOD_IS_INSTALLED ~setup-chriz-bg-rebalance.tp2~ 330", runtime)
            self.assertIn("MOD_IS_INSTALLED ~setup-chriz_challenge_mode.tp2~ 250", runtime)
            for asset in re.findall(r"~%source_dir%/([\w.]+)~", runtime):
                self.assertIn(f"chriz_challenge_mode/lua/{asset}", names)
            self.assertTrue(all(not n.endswith("HANDOFF.md") for n in names))

    def test_weidu_249_list_and_install_uninstall(self) -> None:
        sources = _resolve_source_dirs()
        weidu = _resolve_weidu()
        if sources is None or weidu is None:
            self.skipTest("Source checkouts or WeiDU executable unavailable")
        reb, mod = sources
        with tempfile.TemporaryDirectory() as tmp:
            game = Path(tmp) / "game"
            _make_synthetic_eet_game(game)
            builder.build_package(reb, mod, game, "0.1.0")

            list_proc = subprocess.run(
                [str(weidu), "--no-exit-pause", "--skip-at-view", "--list-components", "setup-chriz_challenge_mode.tp2", "0"],
                cwd=game,
                capture_output=True,
                text=True,
                check=False,
            )
            combined = list_proc.stdout + "\n" + list_proc.stderr
            self.assertEqual(list_proc.returncode, 0, f"WeiDU --list-components failed:\n{combined}")
            self.assertNotIn("PARSE ERROR", combined.upper(), combined)
            for c in builder.COMPONENTS:
                self.assertRegex(combined, rf"(#{c.designated}\b|~\s+{c.designated}\s+)")

            selected = ["100", "110", "120", "130", "140", "150", "200", "250", "320"]
            install_proc = subprocess.run(
                [
                    str(weidu),
                    "--no-exit-pause",
                    "--skip-at-view",
                    "--noautoupdate",
                    "--language", "0",
                    "setup-chriz_challenge_mode.tp2",
                    "--force-install-list", *selected,
                ],
                cwd=game,
                capture_output=True,
                text=True,
                check=False,
            )
            inst_out = install_proc.stdout + "\n" + install_proc.stderr
            self.assertEqual(install_proc.returncode, 0, f"WeiDU install failed:\n{inst_out}")
            self.assertIn("SUCCESSFULLY INSTALLED", inst_out)
            for expected_file in [*RUN_FILES, "CBRCHM.lua", "M_CBRCHM.lua", "M_CZQL.lua", "M_CZSXP.lua", "CZSTL.lua", "M_CBRRES.lua"]:
                self.assertTrue((game / "override" / expected_file).is_file(), f"Missing {expected_file}\n{inst_out}")

            uninst_proc = subprocess.run(
                [
                    str(weidu),
                    "--no-exit-pause",
                    "--skip-at-view",
                    "--noautoupdate",
                    "--language", "0",
                    "setup-chriz_challenge_mode.tp2",
                    "--uninstall",
                ],
                cwd=game,
                capture_output=True,
                text=True,
                check=False,
            )
            uninst_out = uninst_proc.stdout + "\n" + uninst_proc.stderr
            self.assertEqual(uninst_proc.returncode, 0, f"WeiDU uninstall failed:\n{uninst_out}")
            self.assertIn("SUCCESSFULLY REMOVED", uninst_out)
            for removed_file in [*RUN_FILES, "CBRCHM.lua", "M_CBRCHM.lua", "M_CZQL.lua", "M_CZSXP.lua", "CZSTL.lua", "M_CBRRES.lua"]:
                self.assertFalse((game / "override" / removed_file).exists(), f"Leaked {removed_file}")


if __name__ == "__main__":
    unittest.main()
