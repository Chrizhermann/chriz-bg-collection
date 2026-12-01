"""Runtime, UI coexistence, and catalog contract tests for M_CZZDBG.lua + CZZDBG.menu."""

from __future__ import annotations

import json
import os
from pathlib import Path
import tempfile
import unittest
import zipfile

try:
    from lupa import luajit21
except ImportError:
    luajit21 = None


REPO_ROOT = Path(__file__).resolve().parents[2]
M_CZZDBG_PATH = REPO_ROOT / "engine/src/ingame_debug/M_CZZDBG.lua"
CZZDBG_MENU_PATH = REPO_ROOT / "engine/src/ingame_debug/CZZDBG.menu"
M_CZZDBG = M_CZZDBG_PATH.read_text(encoding="utf-8")
CZZDBG_MENU = CZZDBG_MENU_PATH.read_text(encoding="utf-8")
OPTIONAL_SIBLING_CZMS = (
    REPO_ROOT.parent / "chriz-multiplayer-fix/chriz_multiplayer_fix/lua/M_CZMS.lua"
)

CZMS_COMPAT_STUB = """
-- Minimal representative LOAD-screen button injection simulating chriz-multiplayer-fix
-- when the sibling repo is not checked out beside this repository.
EEex_Menu_AddAfterMainFileLoadedListener(function()
    local loadMenu = EEex_Menu_Find("LOAD")
    if not loadMenu or not loadMenu.items then return end
    local cur = loadMenu.items
    local buttonCount = 0
    local sampleRow = nil
    while cur do
        if cur.type == uiItemType.ITEM_BUTTON and cur.area and cur.area.w == 204 and cur.area.h == 44 then
            buttonCount = buttonCount + 1
            if not sampleRow then sampleRow = cur end
        end
        cur = cur.next
    end
    if buttonCount >= 8 and sampleRow then
        for i = 0, 3 do
            EEex_Menu_InjectTemplateInstance("LOAD", "CZMS_SWAP_BTN", "CZMS_" .. i, 616, 164 + i * 146, 86, 36)
        end
    else
        EEex_Menu_InjectTemplateInstance("LOAD", "CZMS_SWAP_BTN", "CZMS_LIST", 40, 710, 150, 44)
    end
end)
"""

IWD_ITEMS = [
    (2, 0, 0, 1024, 768, None),
    (0, 126, 22, 766, 50, None),
    (3, 20, 126, 934, 580, None),
]
for _row, _y in enumerate((130, 276, 422, 566)):
    IWD_ITEMS += [
        (2, 26, _y, 164, 132, None),
        (0, 216, _y + 8, 466, 28, None),
        (0, 216, _y + 42, 466, 24, None),
    ]
    IWD_ITEMS += [(2, x, _y + 78, 30, 48, None) for x in (316, 378, 440, 502, 564, 626)]
    IWD_ITEMS += [(2, 712, _y + 34, 204, 44, "GUIBUTNT"), (2, 712, _y + 82, 204, 44, "GUIBUTNT")]
IWD_ITEMS.append((2, 634, 710, 302, 44, "GUIBUTWT"))

BG_ITEMS = [
    (2, 0, 0, 1024, 768, None),
    (0, 162, 16, 700, 30, None),
    (3, 40, 60, 940, 620, None),
    (2, 622, 710, 204, 44, "GUIOSTLM"),
    (2, 410, 710, 204, 44, "GUIOSTLM"),
    (2, 200, 710, 204, 44, "GUIOSTLM"),
]


def _rects_overlap(a: tuple[int, int, int, int], b: tuple[int, int, int, int]) -> bool:
    ax, ay, aw, ah = a
    bx, by, bw, bh = b
    return ax < bx + bw and ax + aw > bx and ay < by + bh and ay + ah > by


def build_runtime(menu_items, *, multiplayer: bool = False, with_options: bool = True):
    lua = luajit21.LuaRuntime(unpack_returned_tuples=True)
    lua.execute(
        """
        EEex_Active = true
        engine_name = "Test Engine"
        uiStrings = {}
        getUiString = function(key) return uiStrings[key] or key end
        uiItemType = { ITEM_BUTTON = 2 }
        styles = { EEex_Options_Normal = { font = "NORMAL", point = 12 } }
        injected, listeners, popups, infos, loaded, tabs, options = {}, {}, {}, {}, {}, {}, {}
        popup2Button = function(info, okText, okFunc, cancelText)
            popups[#popups + 1] = { info = info, okText = okText, ok = okFunc, cancelText = cancelText }
        end
        popupInfo = function(text) infos[#infos + 1] = text end
        Infinity_TextEditHasFocus = function() return 0 end
        Infinity_IsMenuOnStack = function() return false end
        EEex_Menu_AddAfterMainFileLoadedListener = function(f) listeners[#listeners + 1] = f end
        EEex_Menu_AddTranslationLoadedListener = function() end
        EEex_Menu_LoadFile = function(name) loaded[#loaded + 1] = { name = name, text = uiStrings.CZZDBG_BUTTON } end
        EEex_Menu_GetItemVariant = function(value) return value end
        local function makeItem(t, x, y, w, h, bam)
            return { type = t, area = { x = x, y = y, w = w, h = h },
                     bam = { resref = bam, sequence = 0, scaletoclip = 0 },
                     pad = { x = 1, y = 2, w = 3, h = 4 } }
        end
        function buildMenu(rows)
            local first, last
            for _, r in ipairs(rows) do
                local item = makeItem(r[1], r[2], r[3], r[4], r[5], r[6])
                if last then last.next = item else first = item end
                last = item
            end
            menu = { items = first }
        end
        function appendMenuItem(item)
            if not menu.items then menu.items = item return end
            local cur = menu.items
            while cur.next do cur = cur.next end
            cur.next = item
        end
        EEex_Menu_Find = function(name) return name == "LOAD" and menu or nil end
        EEex_Menu_InjectTemplateInstance = function(menuName, template, id, x, y, w, h)
            local item = { type = uiItemType.ITEM_BUTTON, area = { x = x, y = y, w = w, h = h }, bam = {}, pad = {} }
            injected[#injected + 1] = { menu = menuName, template = template, id = id, item = item }
            if menuName == "LOAD" then appendMenuItem(item) end
            return item
        end
        e = {
            IsMultiplayer = function() return multiplayer end,
            GetActiveEngine = function() return worldScreen end,
        }
        worldScreen = { CheckIfPaused = function() return false end }
        EEex_Sprite_GetInPortrait = function(slot)
            if slot == 0 then
                return {
                    getName = function() return "Charname" end,
                    m_scriptName = { get = function() return "CHARNAME" end },
                    m_baseStats = { m_hitPoints = 42 },
                    m_derivedStats = { m_maxHitPoints = 50 },
                    m_pArea = { m_resref = { get = function() return "AR0700" end } },
                    m_pos = { x = 123, y = 456 },
                }
            end
            return nil
        end
        """
    )
    if with_options:
        lua.execute(
            """
            EEex_Keybinds_FireType = { DOWN = false, UP = true }
            EEex_Key_GetFromName = function(name)
                local keys = { ["Left Ctrl"] = 0x400000E0, ["F12"] = 0x40000045 }
                return keys[name] or 0
            end
            EEex_Options_UnmarshalKeybind = function(str)
                return { modifierKeys = { 0x400000E0 }, keys = { 0x40000045 }, fireType = false }
            end
            EEex_Options_MarshalKeybind = function() return "Left Ctrl+F12|Down" end
            EEex_Options_Private_Storage = {}
            EEex_Options_Private_Storage.__index = EEex_Options_Private_Storage
            EEex_Options_Widget = {}
            EEex_Options_Widget.__index = EEex_Options_Widget
            EEex_Options_ToggleType = { new = function(o) return o or {} end }
            EEex_Options_ClampedAccessor = { new = function(o) return o or {} end }
            EEex_Options_KeybindType = {
                new = function(o)
                    assert(o and o.callback ~= nil, "callback required")
                    return o
                end
            }
            EEex_Options_KeybindAccessor = {
                new = function(o)
                    assert(o and o.keybindID ~= nil, "keybindID required")
                    return {
                        keybindID = o.keybindID,
                        set = function(self, opt, val)
                            registeredKeybinds = registeredKeybinds or {}
                            registeredKeybinds[self.keybindID] = { callback = opt.type.callback, val = val }
                            return val
                        end,
                    }
                end
            }
            EEex_Options_KeybindLuaStorage = {
                new = function(o)
                    assert(o and o.section ~= nil, "section required")
                    assert(o and o.key ~= nil, "key required")
                    local st = { section = o.section, key = o.key }
                    function st:read(option) return option:_getDefault() end
                    function st:write() end
                    return st
                end
            }
            EEex_Options_KeybindWidget = { new = function(o) return o or {} end }
            EEex_Options_Private_LayoutText = { new = function(o) return o end }
            EEex_Options_Option = {
                new = function(o)
                    local obj = setmetatable(o, { __index = {
                        _getDefault = function(self) return self.default end,
                        _read = function(self) return self.storage:read(self) end,
                        _set = function(self, val)
                            if self.accessor and self.accessor.set then
                                return self.accessor:set(self, val)
                            end
                            return val
                        end,
                    } })
                    return obj
                end
            }
            EEex_Options_DisplayEntry = { new = function(o) return o end }
            EEex_Options_Register = function(id, opt) options[id] = opt; return opt end
            EEex_Options_Get = function(id) return options[id] end
            EEex_Options_AddTab = function(label, provider) tabs[#tabs + 1] = { label = label, provider = provider } end
            EEex_Options_Close = function() optionsClosed = true end
            """
        )
    lua.globals().multiplayer = multiplayer
    lua.globals().buildMenu(lua.table_from([lua.table_from(r) for r in menu_items]))
    return lua


class IngameDebugExporterTests(unittest.TestCase):
    def test_static_resref_and_catalog_contracts(self) -> None:
        self.assertLessEqual(len(M_CZZDBG_PATH.stem), 8)
        self.assertLessEqual(len(CZZDBG_MENU_PATH.stem), 8)
        self.assertIn("CZZDBG_TEMPLATES", CZZDBG_MENU)
        self.assertIn('["keybindID"] = "CZZDBG_Hotkey"', M_CZZDBG)
        self.assertIn('["callback"]', M_CZZDBG)
        self.assertIn("pcall(ffi.cdef", M_CZZDBG)

        for flavor in ("bg", "iwd"):
            catalog = (REPO_ROOT / f"hotpatches/{flavor}/catalog.toml").read_text(encoding="utf-8")
            self.assertIn('"override/m_czzdbg.lua"', catalog)
            self.assertIn('"override/czzdbg.menu"', catalog)

    def _assert_load_screen_coexists(self, items, expected_kind: str) -> None:
        lua = build_runtime(items)
        czms_source = (
            OPTIONAL_SIBLING_CZMS.read_text(encoding="utf-8")
            if OPTIONAL_SIBLING_CZMS.is_file()
            else CZMS_COMPAT_STUB
        )
        lua.execute(czms_source)
        lua.execute(M_CZZDBG)
        for listener in list(lua.globals().listeners.values()):
            listener()

        layout = lua.globals().CZZDBG.Layout
        self.assertEqual(layout.kind, expected_kind)
        injected = list(lua.globals().injected.values())
        czzdbg_rects = [
            (i.item.area.x, i.item.area.y, i.item.area.w, i.item.area.h)
            for i in injected
            if i.template.startswith("CZZDBG_")
        ]
        self.assertEqual(len(czzdbg_rects), 4 if expected_kind == "rows" else 1)

        stock_small_rects = [(x, y, w, h) for (_, x, y, w, h, _) in items if w < 700 and h < 300]
        other_injected = [
            (i.item.area.x, i.item.area.y, i.item.area.w, i.item.area.h)
            for i in injected
            if not i.template.startswith("CZZDBG_")
        ]
        for rect in czzdbg_rects:
            for existing in stock_small_rects + other_injected:
                self.assertFalse(_rects_overlap(rect, existing), f"CZZDBG {rect} overlaps {existing}")

    @unittest.skipIf(luajit21 is None, "lupa with luajit21 not installed")
    def test_load_screen_coexists_with_czms_iwd_rows(self) -> None:
        self._assert_load_screen_coexists(IWD_ITEMS, "rows")

    @unittest.skipIf(luajit21 is None, "lupa with luajit21 not installed")
    def test_load_screen_coexists_with_czms_bg_list(self) -> None:
        self._assert_load_screen_coexists(BG_ITEMS, "list")

    @unittest.skipIf(luajit21 is None, "lupa with luajit21 not installed")
    def test_eeex_options_tab_hotkey_and_live_state_capture(self) -> None:
        lua = build_runtime(BG_ITEMS)
        lua.execute(M_CZZDBG)
        for listener in list(lua.globals().listeners.values()):
            listener()

        self.assertTrue(lua.globals().CZZDBG.optionsTabRegistered)
        tabs = list(lua.globals().tabs.values())
        self.assertEqual(len(tabs), 1)
        self.assertEqual(tabs[0].label, "CZZDBG_TAB_TITLE")
        groups = tabs[0].provider()
        entries = list(groups[1].values())
        self.assertEqual(entries[0].optionID, "CZZDBG_ExportAction")
        self.assertEqual(entries[1].optionID, "CZZDBG_Hotkey")
        action_layout = entries[0].widget._buildLayout(entries[0].widget, entries[0], "TabMenu")
        self.assertEqual(action_layout.text, "[ Export Save + Debug ZIP ]")
        self.assertIsNotNone(lua.globals().registeredKeybinds["CZZDBG_Hotkey"])

        with tempfile.TemporaryDirectory() as tmp:
            managed = Path(tmp) / "managed"
            game = managed / "game"
            game.mkdir(parents=True)
            prev_cwd = os.getcwd()
            try:
                os.chdir(game)
                rel = lua.globals().CZZDBG.CaptureLiveState()
                self.assertIsNotNone(rel)
                live_file = (game / rel).resolve()
                data = json.loads(live_file.read_text(encoding="utf-8"))
                self.assertEqual(data["party"][0]["name"], "Charname")
                self.assertEqual(data["party"][0]["area"], "AR0700")
            finally:
                os.chdir(prev_cwd)

    @unittest.skipIf(luajit21 is None, "lupa with luajit21 not installed")
    @unittest.skipIf(os.name != "nt", "Windows tar.exe FFI fallback test")
    def test_fallback_tar_export_creates_redacted_zip_when_launcher_missing(self) -> None:
        lua = build_runtime(BG_ITEMS)
        lua.execute(M_CZZDBG)
        for listener in list(lua.globals().listeners.values()):
            listener()

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            managed = tmp_path / "managed"
            game = managed / "game"
            game.mkdir(parents=True)
            (managed / ".chriz/debug-export").mkdir(parents=True)
            (game / "WeiDU.log").write_text("~EEEX/EEEX.TP2~ #0 #1\n", encoding="utf-8")
            (game / "InfinityLoader.log").write_text("boot ok\n", encoding="utf-8")

            profile = tmp_path / "Documents/Test Engine"
            save_dir = profile / "save/000000002-FallbackSave"
            save_dir.mkdir(parents=True)
            (save_dir / "BALDUR.gam").write_bytes(b"GAMEV2.0")

            lua.globals().test_profile = str(profile)
            lua.execute("CZZDBG.ProfileFolder = function() return test_profile end")

            prev_cwd = os.getcwd()
            try:
                os.chdir(game)
                zip_path = lua.globals().CZZDBG.RunExport(
                    lua.table_from({"trigger": "test", "latest": True})
                )
                self.assertIsNotNone(zip_path)
                zp = Path(zip_path)
                self.assertTrue(zp.is_file())
                with zipfile.ZipFile(zp) as zf:
                    names = set(zf.namelist())
                self.assertTrue(
                    any(name.endswith("save/save/000000002-FallbackSave/BALDUR.gam") for name in names)
                )
                self.assertTrue(any(name.endswith("logs/WeiDU.log") for name in names))
                self.assertTrue(any(name.endswith("live-state.json") for name in names))
            finally:
                os.chdir(prev_cwd)


if __name__ == "__main__":
    unittest.main()
