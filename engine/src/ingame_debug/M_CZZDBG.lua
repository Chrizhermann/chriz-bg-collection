-- In-game Save & Debug ZIP exporter for Chriz Easy BG / Chriz Easy IWD.
--
-- Exposes three surfaces:
--  1) EEex Options -> "Bug Report" tab (click-to-export action + configurable hotkey)
--  2) Global hotkey (default: Ctrl+F12)
--  3) Compact "Bug ZIP" button on the Load Game screen (both list and row layouts)
--
-- Calls the launcher executable headlessly (CreateProcessW with CREATE_NO_WINDOW)
-- so all privacy redaction and receipt collection come from the Rust engine; falls
-- back to Windows tar.exe if the launcher binary is unavailable.

CZZDBG = CZZDBG or {}
local state = CZZDBG
if state.queued then return end
if not EEex_Active then
    print("Save debug exporter: EEex is required")
    return
end

local hasFfi, ffi = pcall(require, "ffi")
if not hasFfi then
    print("Save debug exporter: inactive; EEex LuaJIT is required")
    return
end

local BS = string.char(92)
local CREATE_NO_WINDOW = 0x08000000
local WAIT_TIMEOUT_MS = 15000
local MAX_LIVE_STATE_BYTES = 262144

local TEXT = {
    CZZDBG_BUTTON = "Bug ZIP",
    CZZDBG_TOOLTIP = "Export this save + diagnostics as a ZIP for bug reports",
    CZZDBG_ASK_SAVE = "Export \"%s\" (%s) together with your mod list and logs into a Debug ZIP?",
    CZZDBG_EXPORT = "Export ZIP",
    CZZDBG_DONE = "Debug ZIP created:\n%s\n\nAttach this file when reporting the issue on Discord or GitHub.",
    CZZDBG_OPEN_FOLDER = "Open Folder",
    CZZDBG_FAILED = "Could not create Debug ZIP:\n%s",
    CZZDBG_TAB_TITLE = "Bug Report",
    CZZDBG_OPT_EXPORT_LABEL = "Export Latest Save + Debug ZIP",
    CZZDBG_OPT_EXPORT_DESC = "Creates one privacy-redacted ZIP with your newest save, installed mod list, game logs, and a snapshot of the current party state.",
    CZZDBG_OPT_HOTKEY_LABEL = "Quick Bug-Report Hotkey",
    CZZDBG_OPT_HOTKEY_DESC = "Press this shortcut anytime in-game (default: Ctrl+F12) to capture a live party snapshot and export the newest save + debug ZIP.",
}

local function text(key)
    return TEXT[key] or key
end

local function addUiStrings()
    if type(uiStrings) ~= "table" then return end
    for key, value in pairs(TEXT) do
        uiStrings[key] = value
    end
end

-------------------------------------------------------------------------------
-- Windows FFI (unique CZZDBG_* struct names + pcall guards to coexist with CZMS)
-------------------------------------------------------------------------------

pcall(ffi.cdef, [[
typedef struct { unsigned long Data1; unsigned short Data2; unsigned short Data3; unsigned char Data4[8]; } CZZDBG_GUID;
typedef struct { unsigned long dwLowDateTime; unsigned long dwHighDateTime; } CZZDBG_FILETIME;
typedef struct {
    unsigned long dwFileAttributes;
    CZZDBG_FILETIME ftCreationTime, ftLastAccessTime, ftLastWriteTime;
    unsigned long nFileSizeHigh, nFileSizeLow, dwReserved0, dwReserved1;
    wchar_t cFileName[260];
    wchar_t cAlternateFileName[14];
} CZZDBG_FIND_DATAW;
typedef struct {
    unsigned long cb;
    wchar_t* lpReserved;
    wchar_t* lpDesktop;
    wchar_t* lpTitle;
    unsigned long dwX;
    unsigned long dwY;
    unsigned long dwXSize;
    unsigned long dwYSize;
    unsigned long dwXCountChars;
    unsigned long dwYCountChars;
    unsigned long dwFillAttribute;
    unsigned long dwFlags;
    unsigned short wShowWindow;
    unsigned short cbReserved2;
    unsigned char* lpReserved2;
    void* hStdInput;
    void* hStdOutput;
    void* hStdError;
} CZZDBG_STARTUPINFOW;
typedef struct {
    void* hProcess;
    void* hThread;
    unsigned long dwProcessId;
    unsigned long dwThreadId;
} CZZDBG_PROCESS_INFORMATION;
]])

local function safeCdef(decl)
    pcall(ffi.cdef, decl)
end

safeCdef("int MultiByteToWideChar(unsigned int cp, unsigned long flags, const char* m, int cm, wchar_t* w, int cw);")
safeCdef("int WideCharToMultiByte(unsigned int cp, unsigned long flags, const wchar_t* w, int cw, char* m, int cm, const char* d, int* u);")
safeCdef("unsigned long GetFileAttributesW(const wchar_t* path);")
safeCdef("int CreateDirectoryW(const wchar_t* path, void* security);")
safeCdef("int CopyFileW(const wchar_t* from, const wchar_t* to, int failIfExists);")
safeCdef("int DeleteFileW(const wchar_t* path);")
safeCdef("int RemoveDirectoryW(const wchar_t* path);")
safeCdef("void* FindFirstFileW(const wchar_t* pattern, void* data);")
safeCdef("int FindNextFileW(void* handle, void* data);")
safeCdef("int FindClose(void* handle);")
safeCdef("unsigned long GetCurrentDirectoryW(unsigned long nBufferLength, wchar_t* lpBuffer);")
safeCdef("int CreateProcessW(const wchar_t* app, wchar_t* cmd, void* procAttr, void* threadAttr, int inherit, unsigned long flags, void* env, const wchar_t* cwd, CZZDBG_STARTUPINFOW* si, CZZDBG_PROCESS_INFORMATION* pi);")
safeCdef("unsigned long WaitForSingleObject(void* hHandle, unsigned long dwMilliseconds);")
safeCdef("int GetExitCodeProcess(void* hProcess, unsigned long* lpExitCode);")
safeCdef("int CloseHandle(void* hObject);")
safeCdef("unsigned long GetLastError(void);")
safeCdef("int SHGetKnownFolderPath(const void* rfid, unsigned long dwFlags, void* hToken, wchar_t** ppszPath);")
safeCdef("void CoTaskMemFree(void* pv);")
safeCdef("void* ShellExecuteW(void* hwnd, const wchar_t* op, const wchar_t* file, const wchar_t* params, const wchar_t* dir, int showCmd);")

local kernel32 = ffi.C
local INVALID_ATTRIBUTES = 0xFFFFFFFF
local ATTRIBUTE_DIRECTORY = 0x10
local INVALID_HANDLE = ffi.cast("void*", -1)

local function toWide(s)
    local n = kernel32.MultiByteToWideChar(65001, 0, s, -1, nil, 0)
    local buffer = ffi.new("wchar_t[?]", n)
    kernel32.MultiByteToWideChar(65001, 0, s, -1, buffer, n)
    return buffer
end

local function fromWide(w)
    local n = kernel32.WideCharToMultiByte(65001, 0, w, -1, nil, 0, nil, nil)
    local buffer = ffi.new("char[?]", n)
    kernel32.WideCharToMultiByte(65001, 0, w, -1, buffer, n, nil, nil)
    return ffi.string(buffer)
end

local function exists(path)
    return kernel32.GetFileAttributesW(toWide(path)) ~= INVALID_ATTRIBUTES
end

local function isDirectory(path)
    local attr = kernel32.GetFileAttributesW(toWide(path))
    return attr ~= INVALID_ATTRIBUTES and bit.band(attr, ATTRIBUTE_DIRECTORY) ~= 0
end

local function ensureDir(path)
    if isDirectory(path) then return true end
    return kernel32.CreateDirectoryW(toWide(path), nil) ~= 0 or isDirectory(path)
end

local function currentDirectory()
    local len = kernel32.GetCurrentDirectoryW(0, nil)
    if len == 0 then return nil end
    local buf = ffi.new("wchar_t[?]", len)
    local got = kernel32.GetCurrentDirectoryW(len, buf)
    if got == 0 then return nil end
    return fromWide(buf)
end

local function listFolder(path)
    local entries = {}
    local data = ffi.new("CZZDBG_FIND_DATAW")
    local handle = kernel32.FindFirstFileW(toWide(path .. BS .. "*"), ffi.cast("void*", data))
    if handle == INVALID_HANDLE then return entries end
    repeat
        local name = fromWide(data.cFileName)
        if name ~= "." and name ~= ".." then
            local writeTicks = data.ftLastWriteTime.dwHighDateTime * 4294967296 + data.ftLastWriteTime.dwLowDateTime
            local createTicks = data.ftCreationTime.dwHighDateTime * 4294967296 + data.ftCreationTime.dwLowDateTime
            entries[#entries + 1] = {
                name = name,
                directory = bit.band(data.dwFileAttributes, ATTRIBUTE_DIRECTORY) ~= 0,
                mtime = math.floor(writeTicks / 10000000) - 11644473600,
                ctime = math.floor(createTicks / 10000000) - 11644473600,
            }
        end
    until kernel32.FindNextFileW(handle, ffi.cast("void*", data)) == 0
    kernel32.FindClose(handle)
    return entries
end

local function documentsFolder()
    local shell32 = ffi.load("shell32")
    local ole32 = ffi.load("ole32")
    local documentsId = ffi.new("CZZDBG_GUID", {
        0xFDD39AD0, 0x238F, 0x46AF, { 0xAD, 0xB4, 0x6C, 0x85, 0x48, 0x03, 0x69, 0xC7 }
    })
    local result = ffi.new("wchar_t*[1]")
    if shell32.SHGetKnownFolderPath(ffi.cast("void*", documentsId), 0, nil, result) ~= 0 then
        return nil
    end
    local docs = fromWide(result[0])
    ole32.CoTaskMemFree(result[0])
    return docs
end

local function profileFolder()
    if type(engine_name) ~= "string" or engine_name == "" then return nil end
    local docs = documentsFolder()
    if not docs then return nil end
    return docs .. BS .. engine_name
end
CZZDBG.ProfileFolder = profileFolder

local function quoteArg(arg)
    local s = tostring(arg or "")
    s = s:gsub('"', '\\"')
    return '"' .. s .. '"'
end

local function runHiddenProcess(exePath, args, cwd)
    local cmdParts = { quoteArg(exePath) }
    for _, a in ipairs(args) do
        cmdParts[#cmdParts + 1] = quoteArg(a)
    end
    local cmdStr = table.concat(cmdParts, " ")
    local cmdWide = toWide(cmdStr)
    local si = ffi.new("CZZDBG_STARTUPINFOW")
    si.cb = ffi.sizeof("CZZDBG_STARTUPINFOW")
    local pi = ffi.new("CZZDBG_PROCESS_INFORMATION")
    local ok = kernel32.CreateProcessW(
        toWide(exePath),
        cmdWide,
        nil,
        nil,
        0,
        CREATE_NO_WINDOW,
        nil,
        cwd and toWide(cwd) or nil,
        si,
        pi
    )
    if ok == 0 then
        return false, "CreateProcessW failed (error " .. tostring(tonumber(kernel32.GetLastError())) .. ")"
    end
    local waitRes = kernel32.WaitForSingleObject(pi.hProcess, WAIT_TIMEOUT_MS)
    local exitCode = ffi.new("unsigned long[1]")
    kernel32.GetExitCodeProcess(pi.hProcess, exitCode)
    kernel32.CloseHandle(pi.hThread)
    kernel32.CloseHandle(pi.hProcess)
    if waitRes ~= 0 then
        return false, "exporter process timed out"
    end
    local code = tonumber(exitCode[0]) or 1
    return code == 0, "exit code " .. tostring(code)
end
CZZDBG.RunHiddenProcess = runHiddenProcess

local function openZipFolder(zipPath)
    local ok, shell32 = pcall(ffi.load, "shell32")
    if not ok then return end
    shell32.ShellExecuteW(
        nil,
        toWide("open"),
        toWide("explorer.exe"),
        toWide('/select,"' .. zipPath .. '"'),
        nil,
        1
    )
end
CZZDBG.OpenZipFolder = openZipFolder

-------------------------------------------------------------------------------
-- Minimal pure-Lua JSON encode / decode (for exporter.json & live-state.json)
-------------------------------------------------------------------------------

local function jsonEscape(str)
    return '"' .. tostring(str)
        :gsub("\\", "\\\\")
        :gsub('"', '\\"')
        :gsub("\b", "\\b")
        :gsub("\f", "\\f")
        :gsub("\n", "\\n")
        :gsub("\r", "\\r")
        :gsub("\t", "\\t")
        :gsub("[%z\1-\31]", function(c) return string.format("\\u%04x", string.byte(c)) end)
        .. '"'
end

local function isArray(tbl)
    local maxIdx = 0
    local count = 0
    for k, _ in pairs(tbl) do
        if type(k) ~= "number" or k < 1 or math.floor(k) ~= k then
            return false
        end
        if k > maxIdx then maxIdx = k end
        count = count + 1
    end
    return maxIdx == count
end

local function encodeJson(val)
    local t = type(val)
    if val == nil then return "null" end
    if t == "boolean" then return val and "true" or "false" end
    if t == "number" then
        if val ~= val or val == math.huge or val == -math.huge then return "null" end
        return tostring(val)
    end
    if t == "string" then return jsonEscape(val) end
    if t == "table" then
        if isArray(val) then
            local items = {}
            for i = 1, #val do items[#items + 1] = encodeJson(val[i]) end
            return "[" .. table.concat(items, ",") .. "]"
        else
            local keys = {}
            for k, _ in pairs(val) do
                if type(k) == "string" then keys[#keys + 1] = k end
            end
            table.sort(keys)
            local items = {}
            for _, k in ipairs(keys) do
                items[#items + 1] = jsonEscape(k) .. ":" .. encodeJson(val[k])
            end
            return "{" .. table.concat(items, ",") .. "}"
        end
    end
    return jsonEscape(tostring(val))
end
CZZDBG.EncodeJson = encodeJson

-- Reads simple flat JSON string/bool fields from exporter.json or last-result.json.
local function readFlatJson(path)
    local f = io.open(path, "rb")
    if not f then return nil end
    local raw = f:read("*a")
    f:close()
    if type(raw) ~= "string" or raw == "" then return nil end
    local out = {}
    local pos = 1
    local len = #raw
    local function skipWs()
        while pos <= len and raw:sub(pos, pos):match("%s") do pos = pos + 1 end
    end
    local function parseString()
        if raw:sub(pos, pos) ~= '"' then return nil end
        pos = pos + 1
        local buf = {}
        while pos <= len do
            local ch = raw:sub(pos, pos)
            if ch == '"' then
                pos = pos + 1
                return table.concat(buf)
            elseif ch == "\\" then
                pos = pos + 1
                local esc = raw:sub(pos, pos)
                if esc == "n" then buf[#buf + 1] = "\n"
                elseif esc == "r" then buf[#buf + 1] = "\r"
                elseif esc == "t" then buf[#buf + 1] = "\t"
                else buf[#buf + 1] = esc end
                pos = pos + 1
            else
                buf[#buf + 1] = ch
                pos = pos + 1
            end
        end
        return nil
    end
    skipWs()
    if raw:sub(pos, pos) ~= "{" then return nil end
    pos = pos + 1
    while pos <= len do
        skipWs()
        if raw:sub(pos, pos) == "}" then break end
        local k = parseString()
        if not k then break end
        skipWs()
        if raw:sub(pos, pos) ~= ":" then break end
        pos = pos + 1
        skipWs()
        local ch = raw:sub(pos, pos)
        if ch == '"' then
            out[k] = parseString()
        elseif raw:sub(pos, pos + 3) == "true" then
            out[k] = true
            pos = pos + 4
        elseif raw:sub(pos, pos + 4) == "false" then
            out[k] = false
            pos = pos + 5
        elseif raw:sub(pos, pos + 3) == "null" then
            out[k] = nil
            pos = pos + 4
        else
            local numStr = raw:match("^%-?%d+%.?%d*", pos)
            if numStr then
                out[k] = tonumber(numStr)
                pos = pos + #numStr
            else
                break
            end
        end
        skipWs()
        if raw:sub(pos, pos) == "," then pos = pos + 1 end
    end
    return out
end

-------------------------------------------------------------------------------
-- Live State Snapshot (written to ../.chriz/debug-export/live-state.json)
-------------------------------------------------------------------------------

local function safeStr(getter)
    local ok, val = pcall(getter)
    if ok and val ~= nil then return tostring(val) end
    return nil
end

local function safeNum(getter)
    local ok, val = pcall(getter)
    if ok and type(val) == "number" then return val end
    return nil
end

function CZZDBG.CaptureLiveState()
    local snap = {
        captured_at = os.date("!%Y-%m-%dT%H:%M:%SZ"),
        engine_name = type(engine_name) == "string" and engine_name or nil,
        screen = {
            in_world = (e and worldScreen and pcall(function() return e:GetActiveEngine() == worldScreen end))
                and (select(2, pcall(function() return e:GetActiveEngine() == worldScreen end))) or false,
            load_menu = (Infinity_IsMenuOnStack and Infinity_IsMenuOnStack("LOAD")) and true or false,
            multiplayer = (e and e.IsMultiplayer) and (select(2, pcall(function() return e:IsMultiplayer() end))) or false,
        },
        paused = (worldScreen and worldScreen.CheckIfPaused)
            and (select(2, pcall(function() return worldScreen:CheckIfPaused() end))) or nil,
        party = {},
    }

    if type(EEex_Sprite_GetInPortrait) == "function" then
        for slot = 0, 5 do
            local okSprite, sprite = pcall(EEex_Sprite_GetInPortrait, slot)
            if okSprite and sprite then
                local entry = {
                    slot = slot,
                    name = safeStr(function() return sprite:getName() end),
                    script_name = safeStr(function() return sprite.m_scriptName:get() end),
                    hp = safeNum(function() return sprite.m_baseStats.m_hitPoints end)
                        or safeNum(function() return sprite.m_curHP end),
                    max_hp = safeNum(function() return sprite.m_derivedStats.m_maxHitPoints end)
                        or safeNum(function() return sprite.m_maxHP end),
                    area = safeStr(function() return sprite.m_pArea and sprite.m_pArea.m_resref:get() end),
                    x = safeNum(function() return sprite.m_pos.x end),
                    y = safeNum(function() return sprite.m_pos.y end),
                    effects = {},
                }
                local okFx = pcall(function()
                    if EEex_Utility_IterateCPtrList and sprite.m_timedEffectList then
                        local count = 0
                        EEex_Utility_IterateCPtrList(sprite.m_timedEffectList, function(fx)
                            count = count + 1
                            if count > 40 then return true end
                            entry.effects[#entry.effects + 1] = {
                                opcode = fx.m_effectId,
                                res = fx.m_res and fx.m_res:get() or nil,
                            }
                        end)
                    end
                end)
                if not okFx then entry.effects = nil end
                snap.party[#snap.party + 1] = entry
            end
        end
    end

    local encoded = encodeJson(snap)
    if #encoded > MAX_LIVE_STATE_BYTES then
        snap.party = { truncated = true }
        encoded = encodeJson(snap)
    end

    ensureDir(".." .. BS .. ".chriz")
    ensureDir(".." .. BS .. ".chriz" .. BS .. "debug-export")
    local liveRel = ".." .. BS .. ".chriz" .. BS .. "debug-export" .. BS .. "live-state.json"
    local f = io.open(liveRel, "wb")
    if not f then return nil end
    f:write(encoded)
    f:close()
    return liveRel
end

-------------------------------------------------------------------------------
-- Fallback ZIP creation via Windows tar.exe (when launcher_exe is unavailable)
-------------------------------------------------------------------------------

local function redactFallbackText(s)
    local out = tostring(s or "")
    for _, envName in ipairs({ "USERPROFILE", "HOME" }) do
        local val = os.getenv(envName)
        if val and #val >= 3 then
            local escaped = val:gsub("([%(%)%.%%%+%-%*%?%[%]%^%$])", "%%%1")
            out = out:gsub(escaped, "<redacted-home>")
            local slashEsc = val:gsub("\\", "/"):gsub("([%(%)%.%%%+%-%*%?%[%]%^%$])", "%%%1")
            out = out:gsub(slashEsc, "<redacted-home>")
        end
    end
    for _, envName in ipairs({ "USERNAME", "USER", "COMPUTERNAME", "HOSTNAME" }) do
        local val = os.getenv(envName)
        if val and #val >= 3 then
            local tag = (envName == "COMPUTERNAME" or envName == "HOSTNAME") and "<redacted-computer>" or "<redacted-user>"
            local escaped = val:gsub("([%(%)%.%%%+%-%*%?%[%]%^%$])", "%%%1")
            out = out:gsub(escaped, tag)
        end
    end
    return out
end

local function copyRedactedFile(src, dst, maxBytes)
    local f = io.open(src, "rb")
    if not f then return false end
    local data = f:read("*a")
    f:close()
    if type(data) ~= "string" then return false end
    if maxBytes and #data > maxBytes then
        data = "[truncated]\n" .. data:sub(#data - maxBytes + 1)
    end
    local out = io.open(dst, "wb")
    if not out then return false end
    out:write(redactFallbackText(data))
    out:close()
    return true
end

local function findLatestSave(profile)
    local best
    for _, mode in ipairs({ "save", "mpsave", "bpsave" }) do
        local modeDir = profile .. BS .. mode
        if isDirectory(modeDir) then
            for _, slot in ipairs(listFolder(modeDir)) do
                if slot.directory then
                    local gam = modeDir .. BS .. slot.name .. BS .. "BALDUR.gam"
                    if exists(gam) then
                        local entries = listFolder(modeDir .. BS .. slot.name)
                        local mtime = slot.mtime
                        for _, fe in ipairs(entries) do
                            if fe.name:lower() == "baldur.gam" then mtime = fe.mtime break end
                        end
                        if not best or mtime > best.mtime then
                            best = { mode = mode, folder = slot.name, mtime = mtime }
                        end
                    end
                end
            end
        end
    end
    return best
end

local function clearDirRecursive(dir)
    if not isDirectory(dir) then return end
    for _, entry in ipairs(listFolder(dir)) do
        local full = dir .. BS .. entry.name
        if entry.directory then
            clearDirRecursive(full)
            kernel32.RemoveDirectoryW(toWide(full))
        else
            kernel32.DeleteFileW(toWide(full))
        end
    end
    kernel32.RemoveDirectoryW(toWide(dir))
end

local function fallbackTarExport(opts, meta)
    local profile = CZZDBG.ProfileFolder()
    if not profile then return nil, "could not locate the game's Documents profile folder" end
    local reportsDir = profile .. BS .. "Bug Reports"
    if not ensureDir(profile) or not ensureDir(reportsDir) then
        return nil, "could not create Bug Reports folder"
    end
    local shortName = (meta and meta.product_short_name) or "CEBG"
    local stamp = os.date("!%Y%m%d-%H%M%S")
    local zipPath = reportsDir .. BS .. shortName .. "-Debug-" .. stamp .. ".zip"
    local suffix = 2
    while exists(zipPath) do
        zipPath = reportsDir .. BS .. shortName .. "-Debug-" .. stamp .. "-" .. tostring(suffix) .. ".zip"
        suffix = suffix + 1
    end

    local stage = ".." .. BS .. ".chriz" .. BS .. "debug-export" .. BS .. "stage"
    clearDirRecursive(stage)
    ensureDir(".." .. BS .. ".chriz")
    ensureDir(".." .. BS .. ".chriz" .. BS .. "debug-export")
    ensureDir(stage)
    ensureDir(stage .. BS .. "logs")

    local chosen = nil
    if opts.saveFolder and opts.saveMode then
        chosen = { mode = opts.saveMode, folder = opts.saveFolder }
    elseif opts.latest then
        chosen = findLatestSave(profile)
    end
    if chosen then
        local srcSave = profile .. BS .. chosen.mode .. BS .. chosen.folder
        if isDirectory(srcSave) then
            ensureDir(stage .. BS .. "save")
            ensureDir(stage .. BS .. "save" .. BS .. chosen.mode)
            local dstSave = stage .. BS .. "save" .. BS .. chosen.mode .. BS .. chosen.folder
            ensureDir(dstSave)
            for _, entry in ipairs(listFolder(srcSave)) do
                if not entry.directory and not entry.name:lower():match("^%.cloud") then
                    kernel32.CopyFileW(toWide(srcSave .. BS .. entry.name), toWide(dstSave .. BS .. entry.name), 0)
                end
            end
        end
    end

    copyRedactedFile("WeiDU.log", stage .. BS .. "logs" .. BS .. "WeiDU.log")
    copyRedactedFile("InfinityLoader.log", stage .. BS .. "logs" .. BS .. "InfinityLoader.log", 2097152)
    copyRedactedFile(".." .. BS .. ".chriz" .. BS .. "debug-export" .. BS .. "live-state.json",
        stage .. BS .. "live-state.json")

    local summary = io.open(stage .. BS .. "START-HERE.txt", "wb")
    if summary then
        summary:write("Fallback Save & Debug Bundle (" .. tostring(opts.trigger or "ingame") .. ")\n")
        if chosen then
            summary:write("Included save: save/" .. chosen.mode .. "/" .. chosen.folder .. "\n")
        else
            summary:write("Included save: none\n")
        end
        summary:close()
    end

    local tarExe = (os.getenv("SystemRoot") or "C:\\Windows") .. "\\System32\\tar.exe"
    local ok, err = runHiddenProcess(tarExe, { "-a", "-c", "-f", zipPath, "-C", stage, "." }, nil)
    clearDirRecursive(stage)
    if not ok then
        return nil, "tar fallback failed (" .. tostring(err) .. ")"
    end
    return zipPath
end

-------------------------------------------------------------------------------
-- Export Runner
-------------------------------------------------------------------------------

function CZZDBG.RunExport(opts)
    opts = opts or { trigger = "ingame", latest = true }
    if state.exportBusy then return end
    state.exportBusy = true

    local okRun, zipPath, errMsg = pcall(function()
        CZZDBG.CaptureLiveState()

        local cwd = currentDirectory()
        local gameRoot = cwd or "."
        local exporterPath = ".." .. BS .. ".chriz" .. BS .. "debug-export" .. BS .. "exporter.json"
        local meta = readFlatJson(exporterPath)

        local launcherExe = meta and meta.launcher_exe
        if type(launcherExe) == "string" and launcherExe ~= "" and exists(launcherExe) then
            local managedRoot = (meta and meta.managed_root) or (gameRoot .. BS .. "..")
            local liveAbs = gameRoot .. BS .. ".." .. BS .. ".chriz" .. BS .. "debug-export" .. BS .. "live-state.json"
            local resultRel = ".." .. BS .. ".chriz" .. BS .. "debug-export" .. BS .. "last-result.json"
            local resultAbs = gameRoot .. BS .. ".." .. BS .. ".chriz" .. BS .. "debug-export" .. BS .. "last-result.json"
            if exists(resultRel) then kernel32.DeleteFileW(toWide(resultRel)) end

            local args = {
                "--export-save-debug",
                "--managed-root", managedRoot,
                "--trigger", opts.trigger or "ingame",
                "--live-state", liveAbs,
                "--result-file", resultAbs,
            }
            if opts.saveFolder and opts.saveMode then
                args[#args + 1] = "--save-mode"
                args[#args + 1] = opts.saveMode
                args[#args + 1] = "--save-folder"
                args[#args + 1] = opts.saveFolder
                if opts.saveTime then
                    args[#args + 1] = "--save-time"
                    args[#args + 1] = tostring(opts.saveTime)
                end
            elseif opts.latest then
                args[#args + 1] = "--latest-save"
            else
                args[#args + 1] = "--no-save"
            end

            local procOk, procErr = runHiddenProcess(launcherExe, args, nil)
            local res = readFlatJson(resultRel)
            if procOk and res and res.ok == true and type(res.path) == "string" then
                return res.path, nil
            end
            local detail = (res and type(res.error) == "string" and res.error) or procErr
            return nil, detail
        end

        return fallbackTarExport(opts, meta)
    end)

    state.exportBusy = false

    addUiStrings()
    if not okRun then
        if popupInfo then popupInfo(string.format(text("CZZDBG_FAILED"), tostring(zipPath))) end
        return nil, tostring(zipPath)
    end
    if not zipPath then
        if popupInfo then popupInfo(string.format(text("CZZDBG_FAILED"), tostring(errMsg))) end
        return nil, tostring(errMsg)
    end

    if popup2Button then
        popup2Button(
            string.format(text("CZZDBG_DONE"), zipPath),
            "CZZDBG_OPEN_FOLDER",
            function() openZipFolder(zipPath) end,
            "CANCEL_BUTTON"
        )
    elseif popupInfo then
        popupInfo(string.format(text("CZZDBG_DONE"), zipPath))
    end
    return zipPath
end

-------------------------------------------------------------------------------
-- Surface 1 & 2: EEex Options ("Bug Report" tab) + Global Hotkey (Ctrl+F12)
-------------------------------------------------------------------------------

function CZZDBG.ExportFromOptions()
    if type(EEex_Options_Close) == "function" then
        pcall(EEex_Options_Close)
    end
    CZZDBG.RunExport({ trigger = "ingame-options", latest = true })
end

function CZZDBG.TriggerHotkey()
    if type(Infinity_TextEditHasFocus) == "function" and Infinity_TextEditHasFocus() ~= 0 then
        return
    end
    CZZDBG.RunExport({ trigger = "ingame-hotkey", latest = true })
end

local function makeNoopStorage()
    local storage = {}
    storage.__index = storage
    setmetatable(storage, EEex_Options_Private_Storage)
    function storage:read(option) return option:_getDefault() end
    function storage:write() end
    storage.new = function(o)
        o = o or {}
        setmetatable(o, storage)
        return o
    end
    return storage
end

local function makeActionWidget()
    local widget = {}
    widget.__index = widget
    setmetatable(widget, EEex_Options_Widget)
    widget.new = function(o)
        o = o or {}
        setmetatable(o, widget)
        if widget._init then widget._init(o) end
        return o
    end
    function widget:_buildLayout(_, menuName)
        local normalStyle = styles and styles["EEex_Options_Normal"]
        return EEex_Options_Private_LayoutText.new({
            ["menuName"]  = menuName,
            ["font"]      = normalStyle and normalStyle.font or "NORMAL",
            ["point"]     = normalStyle and normalStyle.point or 12,
            ["color"]     = 0xFF64D8FF,
            ["text"]      = "[ Export Save + Debug ZIP ]",
            ["translate"] = false,
            ["action"]    = function() CZZDBG.ExportFromOptions() end,
        })
    end
    return widget
end

local function registerOptionsTab()
    if not EEex_Options_AddTab or not EEex_Options_Register or not EEex_Options_Option
        or not EEex_Options_DisplayEntry or not EEex_Options_Widget
        or not EEex_Options_Private_LayoutText or not EEex_Options_Private_Storage then
        return
    end

    local NoopStorage = makeNoopStorage()
    local ActionWidget = makeActionWidget()

    EEex_Options_Register("CZZDBG_ExportAction", EEex_Options_Option.new({
        ["default"]  = 0,
        ["type"]     = EEex_Options_ToggleType.new(),
        ["accessor"] = EEex_Options_ClampedAccessor.new({ ["min"] = 0, ["max"] = 0 }),
        ["storage"]  = NoopStorage.new(),
    }))

    local hasKeybind = EEex_Options_KeybindType and EEex_Options_KeybindWidget
        and EEex_Options_KeybindAccessor and EEex_Options_KeybindLuaStorage
        and EEex_Options_UnmarshalKeybind and EEex_Keybinds_FireType

    if hasKeybind then
        EEex_Options_Register("CZZDBG_Hotkey", EEex_Options_Option.new({
            ["default"]  = EEex_Options_UnmarshalKeybind("Left Ctrl+F12|Down"),
            ["type"]     = EEex_Options_KeybindType.new({
                ["lockedFireType"] = EEex_Keybinds_FireType.DOWN,
                ["callback"]       = function() CZZDBG.TriggerHotkey() end,
            }),
            ["accessor"] = EEex_Options_KeybindAccessor.new({ ["keybindID"] = "CZZDBG_Hotkey" }),
            ["storage"]  = EEex_Options_KeybindLuaStorage.new({
                ["section"] = "Chriz Debug Export",
                ["key"]     = "Hotkey",
            }),
        }))
    end

    EEex_Options_AddTab("CZZDBG_TAB_TITLE", function()
        local entries = {
            EEex_Options_DisplayEntry.new({
                ["optionID"]    = "CZZDBG_ExportAction",
                ["label"]       = "CZZDBG_OPT_EXPORT_LABEL",
                ["description"] = "CZZDBG_OPT_EXPORT_DESC",
                ["widget"]      = ActionWidget.new(),
            }),
        }
        if hasKeybind then
            entries[#entries + 1] = EEex_Options_DisplayEntry.new({
                ["optionID"]    = "CZZDBG_Hotkey",
                ["label"]       = "CZZDBG_OPT_HOTKEY_LABEL",
                ["description"] = "CZZDBG_OPT_HOTKEY_DESC",
                ["widget"]      = EEex_Options_KeybindWidget.new(),
            })
        end
        return { entries }
    end)

    if hasKeybind and type(EEex_Options_Get) == "function" then
        local opt = EEex_Options_Get("CZZDBG_Hotkey")
        if opt and opt._read and opt._set then
            local val = opt:_read()
            if val ~= nil then opt:_set(val, true) end
        end
    end
    state.optionsTabRegistered = true
end

-------------------------------------------------------------------------------
-- Surface 3: Load Screen "Bug ZIP" Button (row layout on IWD, list layout on BG)
-------------------------------------------------------------------------------

function CZZDBG.Available()
    return not (type(gameSaves) == "table" and gameSaves.isImporting == 1)
end

local function saveFiles()
    local files = gameSaves and gameSaves.files
    return type(files) == "table" and files or {}
end

local function rowSave(row)
    return saveFiles()[row + (tonumber(loadSaveOffset) or 0)]
end

local function selectedSave()
    return type(currentSave) == "number" and saveFiles()[currentSave] or nil
end

local function currentSaveMode()
    if e and e.IsMultiplayer and e:IsMultiplayer() then
        return "mpsave"
    end
    if type(gameSaves) == "table" and gameSaves.isBlackPits == 1 then
        return "bpsave"
    end
    return "save"
end

local function askAndExport(save)
    local name = save.slotName or save.fileName
    local when = ((save.chapter or "") .. " " .. (save.time or "")):gsub("^%s+", ""):gsub("%s+$", "")
    local mode = currentSaveMode()
    addUiStrings()
    popup2Button(
        string.format(text("CZZDBG_ASK_SAVE"), name, when ~= "" and when or mode),
        "CZZDBG_EXPORT",
        function()
            CZZDBG.RunExport({
                trigger = "ingame-load-screen",
                saveMode = mode,
                saveFolder = save.fileName,
                saveTime = save.fileTime,
            })
        end,
        "CANCEL_BUTTON"
    )
end

function CZZDBG.ButtonText()
    return text("CZZDBG_BUTTON")
end

function CZZDBG.ButtonTooltip()
    return text("CZZDBG_TOOLTIP")
end

function CZZDBG.SelectedClickable()
    return selectedSave() ~= nil
end

function CZZDBG.SelectedAction()
    local save = selectedSave()
    if save and CZZDBG.Available() then askAndExport(save) end
end

function CZZDBG.RowEnabled(row)
    return rowSave(row) ~= nil and CZZDBG.Available()
end

function CZZDBG.RowAction(row)
    local save = rowSave(row)
    if save and CZZDBG.Available() then askAndExport(save) end
end

local function eachItem(menu)
    local item = menu.items
    return function()
        local current = item
        if current then item = current.next end
        return current
    end
end

local function isBig(area)
    return area.w >= 700 or area.h >= 300
end

local function hasBam(item)
    return item.type == uiItemType.ITEM_BUTTON and EEex_Menu_GetItemVariant(item.bam.resref) ~= nil
end

local function isFree(menu, x, y, w, h)
    for item in eachItem(menu) do
        local a = item.area
        if not isBig(a) and x < a.x + a.w + 4 and x + w > a.x - 4 and y < a.y + a.h and y + h > a.y then
            return false
        end
    end
    return true
end

local function findRows(menu)
    local rows = {}
    for item in eachItem(menu) do
        local a = item.area
        if item.type == uiItemType.ITEM_BUTTON and a.x < 100 and a.w >= 140 and a.h >= 100 and not isBig(a) then
            rows[#rows + 1] = { x = a.x, y = a.y, w = a.w, h = a.h }
        end
    end
    table.sort(rows, function(r1, r2) return r1.y < r2.y end)
    return rows
end

local function rowSpot(menu, row)
    local load
    for item in eachItem(menu) do
        local a = item.area
        if a.y >= row.y and a.y < row.y + row.h and a.x > row.x + row.w and not isBig(a) then
            if hasBam(item) and a.w >= 120 and a.h >= 30 and a.h <= 70 and (not load or a.y < load.area.y) then
                load = item
            end
        end
    end
    if not load then return nil end
    local h = math.min(30, math.max(26, load.area.y - row.y - 4))
    local spot = { x = load.area.x, y = row.y + 2, w = load.area.w, h = h, model = load }
    if not isFree(menu, spot.x, spot.y, spot.w, spot.h) then return nil end
    return spot
end

local function screenWidth(menu)
    local width = 0
    for item in eachItem(menu) do width = math.max(width, item.area.x + item.area.w) end
    return width > 0 and width or 1024
end

local function bottomSpot(menu)
    local model
    local rightmostEnd = 0
    for item in eachItem(menu) do
        local a = item.area
        if hasBam(item) and a.w >= 120 and a.h >= 30 and a.h <= 70 then
            if not model or a.y > model.area.y or (a.y == model.area.y and a.x > model.area.x) then
                model = item
            end
        end
    end
    if not model then return nil end
    local m = model.area
    for item in eachItem(menu) do
        local a = item.area
        if not isBig(a) and a.y < m.y + m.h and a.y + a.h > m.y then
            if a.x + a.w > rightmostEnd then rightmostEnd = a.x + a.w end
        end
    end
    local screen = screenWidth(menu)
    for _, scale in ipairs({ 0.85, 0.72, 0.62 }) do
        local w = math.floor(m.w * scale)
        local candidates = {}
        if rightmostEnd > 0 then candidates[#candidates + 1] = rightmostEnd + 12 end
        for x = screen - w - 12, 12, -4 do candidates[#candidates + 1] = x end
        for _, x in ipairs(candidates) do
            if x >= 12 and x + w <= screen - 12 and isFree(menu, x, m.y, w, m.h) then
                return { x = x, y = m.y, w = w, h = m.h, model = model }
            end
        end
    end
    return { x = math.max(12, screen - math.floor(m.w * 0.85) - 12), y = m.y - m.h - 6, w = math.floor(m.w * 0.85), h = m.h, model = model }
end

local function inject(template, id, spot)
    local button = EEex_Menu_InjectTemplateInstance("LOAD", template, id, spot.x, spot.y, spot.w, spot.h)
    local model = spot.model
    button.bam.resref = model.bam.resref
    button.bam.sequence = model.bam.sequence
    button.bam.scaletoclip = (spot.w < model.area.w or spot.h < model.area.h) and 1 or 0
    button.pad.x, button.pad.y, button.pad.w, button.pad.h = model.pad.x, model.pad.y, model.pad.w, model.pad.h
end

local function installLoadScreen()
    local menu = EEex_Menu_Find("LOAD")
    if not menu then return end
    local layout = { kind = "none", spots = {} }
    state.Layout = layout

    local rows = findRows(menu)
    local spots = {}
    for i, row in ipairs(rows) do
        local spot = rowSpot(menu, row)
        if not spot then
            spots = {}
            break
        end
        spots[i] = spot
    end
    if #rows > 0 and #spots == #rows then
        layout.kind = "rows"
        for i, spot in ipairs(spots) do
            inject("CZZDBG_TEMPLATE_RowButton", i, spot)
            layout.spots[i] = string.format("%d %d %d %d", spot.x, spot.y, spot.w, spot.h)
        end
        return
    end

    local spot = bottomSpot(menu)
    if not spot then return end
    layout.kind = "list"
    inject("CZZDBG_TEMPLATE_SelectedButton", 1, spot)
    layout.spots[1] = string.format("%d %d %d %d", spot.x, spot.y, spot.w, spot.h)
end

state.queued = true
if EEex_Menu_AddTranslationLoadedListener then
    EEex_Menu_AddTranslationLoadedListener(addUiStrings)
end
EEex_Menu_AddAfterMainFileLoadedListener(function()
    addUiStrings()
    EEex_Menu_LoadFile("CZZDBG")
    local okOpt, errOpt = pcall(registerOptionsTab)
    if not okOpt then print("Save debug exporter options tab: " .. tostring(errOpt)) end
    local okLoad, errLoad = pcall(installLoadScreen)
    if not okLoad then print("Save debug exporter Load screen: " .. tostring(errLoad)) end
end)
