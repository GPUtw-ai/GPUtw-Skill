"""Capture real screenshots of GPUtw MCP for Windows for the documentation site.

Run on Windows from the repository root, in an interactive desktop session:

    python site/scripts/capture-screenshots.py

The script copies the portable package, replaces its executables with freshly built ones,
and runs everything inside the isolated test group `docs-shots` (GPUTW_MCP_INSTANCE), so the
interactive user's keys, projects and settings are never read or shown. Demo keys are
fake, are never checked against GPUtw (they are marked as checked in the test group's
keys.json), and are removed again together with every other piece of demo state.

Output: site/public/screenshots/<lang>/{manager-keys,manager-skill,dialog-add-key,
dialog-connect,tray-menu}.png for each language, plus tray-starting.png,
tray-connected.png and app-icon.png in site/public/screenshots/.
"""

import argparse
import ctypes as C
from ctypes import wintypes as W
import datetime as dt
import json
import os
from pathlib import Path
from queue import Empty, Queue
import shutil
import subprocess
import sys
import threading
import time
from uuid import uuid4

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
INSTANCE = "docs-shots"
LANGS = ("en", "zh-TW")
TIMEOUT = 20
DEMO_MARKER = ".gputw-docs-demo"

# Window messages and control IDs (see tray/src/gui/manager.rs and tray/src/tray.rs).
WM_CLOSE = 0x0010
WM_KEYDOWN = 0x0100
WM_COMMAND = 0x0111
WM_CANCELMODE = 0x001F
WM_SETFOCUS = 0x0007
WM_NCACTIVATE = 0x0086
WM_CONTEXTMENU = 0x007B
WM_APP = 0x8000
TRAY_MESSAGE = WM_APP + 1
VK_ESCAPE = 0x1B
IDCANCEL = 2
TAB, KEY_LIST, ADD, CONNECT = 10, 17, 20, 26
TCM_SETCURFOCUS = 0x1330
LVM_GETITEMCOUNT = 0x1004
LVM_SETITEMSTATE = 0x102B
LVM_GETITEMTEXTW = 0x1073
LVIS_FOCUSED, LVIS_SELECTED = 0x1, 0x2
PW_RENDERFULLCONTENT = 2
DWMWA_EXTENDED_FRAME_BOUNDS = 9
SRCCOPY, CAPTUREBLT = 0x00CC0020, 0x40000000
SMTO_ABORTIFHUNG = 0x2

user = C.WinDLL("user32", use_last_error=True)
gdi = C.WinDLL("gdi32", use_last_error=True)
kernel = C.WinDLL("kernel32", use_last_error=True)
shell = C.WinDLL("shell32", use_last_error=True)
dwm = C.WinDLL("dwmapi")

window_callback = C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)
user.EnumWindows.argtypes = (window_callback, W.LPARAM)
user.GetClassNameW.argtypes = (W.HWND, W.LPWSTR, C.c_int)
user.GetWindowThreadProcessId.argtypes = (W.HWND, C.POINTER(W.DWORD))
user.GetWindowThreadProcessId.restype = W.DWORD
user.PostMessageW.argtypes = (W.HWND, W.UINT, W.WPARAM, W.LPARAM)
user.PostMessageW.restype = W.BOOL
user.SendMessageTimeoutW.argtypes = (
    W.HWND, W.UINT, W.WPARAM, W.LPARAM, W.UINT, W.UINT, C.POINTER(C.c_size_t)
)
user.SendMessageTimeoutW.restype = C.c_size_t
user.GetDlgItem.argtypes = (W.HWND, C.c_int)
user.GetDlgItem.restype = W.HWND
user.IsWindowVisible.argtypes = (W.HWND,)
user.IsWindow.argtypes = (W.HWND,)
user.GetWindowRect.argtypes = (W.HWND, C.POINTER(W.RECT))
user.GetDC.argtypes = (W.HWND,)
user.GetDC.restype = W.HDC
user.ReleaseDC.argtypes = (W.HWND, W.HDC)
user.PrintWindow.argtypes = (W.HWND, W.HDC, W.UINT)
user.GetDpiForWindow.argtypes = (W.HWND,)
user.GetDpiForWindow.restype = W.UINT
user.SetProcessDpiAwarenessContext.argtypes = (W.HANDLE,)
user.SystemParametersInfoW.argtypes = (W.UINT, W.UINT, W.LPVOID, W.UINT)
user.SetForegroundWindow.argtypes = (W.HWND,)
user.AllowSetForegroundWindow.argtypes = (W.DWORD,)
gdi.CreateCompatibleDC.argtypes = (W.HDC,)
gdi.CreateCompatibleDC.restype = W.HDC
gdi.CreateDIBSection.argtypes = (
    W.HDC, W.LPVOID, W.UINT, C.POINTER(W.LPVOID), W.HANDLE, W.DWORD
)
gdi.CreateDIBSection.restype = W.HBITMAP
gdi.SelectObject.argtypes = (W.HDC, W.HGDIOBJ)
gdi.SelectObject.restype = W.HGDIOBJ
gdi.DeleteObject.argtypes = (W.HGDIOBJ,)
gdi.DeleteDC.argtypes = (W.HDC,)
gdi.BitBlt.argtypes = (
    W.HDC, C.c_int, C.c_int, C.c_int, C.c_int, W.HDC, C.c_int, C.c_int, W.DWORD
)
dwm.DwmGetWindowAttribute.argtypes = (W.HWND, W.DWORD, W.LPVOID, W.DWORD)
kernel.OpenProcess.argtypes = (W.DWORD, W.BOOL, W.DWORD)
kernel.OpenProcess.restype = W.HANDLE
kernel.VirtualAllocEx.argtypes = (W.HANDLE, W.LPVOID, C.c_size_t, W.DWORD, W.DWORD)
kernel.VirtualAllocEx.restype = W.LPVOID
kernel.VirtualFreeEx.argtypes = (W.HANDLE, W.LPVOID, C.c_size_t, W.DWORD)
kernel.WriteProcessMemory.argtypes = (
    W.HANDLE, W.LPVOID, W.LPCVOID, C.c_size_t, C.POINTER(C.c_size_t)
)
kernel.ReadProcessMemory.argtypes = (
    W.HANDLE, W.LPCVOID, W.LPVOID, C.c_size_t, C.POINTER(C.c_size_t)
)
kernel.CloseHandle.argtypes = (W.HANDLE,)


class NotifyIconIdentifier(C.Structure):
    _fields_ = [
        ("cbSize", W.DWORD),
        ("hWnd", W.HWND),
        ("uID", W.UINT),
        ("guidItem", C.c_ubyte * 16),
    ]


shell.Shell_NotifyIconGetRect.argtypes = (C.POINTER(NotifyIconIdentifier), C.POINTER(W.RECT))
shell.Shell_NotifyIconGetRect.restype = W.LONG


class LVITEMW(C.Structure):
    _fields_ = [
        ("mask", W.UINT),
        ("iItem", C.c_int),
        ("iSubItem", C.c_int),
        ("state", W.UINT),
        ("stateMask", W.UINT),
        ("pszText", C.c_void_p),
        ("cchTextMax", C.c_int),
        ("iImage", C.c_int),
        ("lParam", W.LPARAM),
        ("iIndent", C.c_int),
        ("iGroupId", C.c_int),
        ("cColumns", W.UINT),
        ("puColumns", C.c_void_p),
        ("piColFmt", C.c_void_p),
        ("iGroup", C.c_int),
    ]


class BITMAPINFOHEADER(C.Structure):
    _fields_ = [
        ("biSize", W.DWORD),
        ("biWidth", W.LONG),
        ("biHeight", W.LONG),
        ("biPlanes", W.WORD),
        ("biBitCount", W.WORD),
        ("biCompression", W.DWORD),
        ("biSizeImage", W.DWORD),
        ("biXPelsPerMeter", W.LONG),
        ("biYPelsPerMeter", W.LONG),
        ("biClrUsed", W.DWORD),
        ("biClrImportant", W.DWORD),
    ]


# --------------------------------------------------------------------------- helpers


def log(message):
    print(message, flush=True)


def wait_for(condition, description, timeout=TIMEOUT):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if result := condition():
            return result
        time.sleep(0.05)
    raise RuntimeError(f"Timed out waiting for {description}.")


def window_pid(hwnd):
    pid = W.DWORD()
    user.GetWindowThreadProcessId(hwnd, C.byref(pid))
    return pid.value


def find_windows(class_name, pid=None, visible=True):
    found = []

    @window_callback
    def visit(hwnd, _):
        name = C.create_unicode_buffer(256)
        user.GetClassNameW(hwnd, name, len(name))
        if (
            name.value == class_name
            and (pid is None or window_pid(hwnd) == pid)
            and (not visible or user.IsWindowVisible(hwnd))
        ):
            found.append(hwnd)
        return True

    user.EnumWindows(visit, 0)
    return found


def icon_registered(hwnd):
    identifier = NotifyIconIdentifier(C.sizeof(NotifyIconIdentifier), hwnd, 1)
    return shell.Shell_NotifyIconGetRect(C.byref(identifier), C.byref(W.RECT())) == 0


def post(hwnd, message, wparam=0, lparam=0):
    if not user.PostMessageW(hwnd, message, wparam, lparam):
        raise C.WinError(C.get_last_error())


def send(hwnd, message, wparam=0, lparam=0):
    result = C.c_size_t()
    if not user.SendMessageTimeoutW(
        hwnd, message, wparam, lparam, SMTO_ABORTIFHUNG, 10_000, C.byref(result)
    ):
        raise C.WinError(C.get_last_error())
    return result.value


def window_rect(hwnd):
    rect = W.RECT()
    if not user.GetWindowRect(hwnd, C.byref(rect)):
        raise C.WinError(C.get_last_error())
    return rect


def frame_bounds(hwnd):
    rect = W.RECT()
    if dwm.DwmGetWindowAttribute(
        hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, C.byref(rect), C.sizeof(rect)
    ) != 0:
        return window_rect(hwnd)
    return rect


def is_windows_11():
    return sys.getwindowsversion().build >= 22000


def round_corners(image, radius):
    """Windows 11 draws rounded corners; make the pixels outside them transparent."""
    if radius <= 0:
        return image
    mask = Image.new("L", image.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, image.width - 1, image.height - 1), radius=radius, fill=255
    )
    image = image.convert("RGBA")
    image.putalpha(mask)
    return image


def bitmap(width, height):
    """A top-down 32-bit DIB section selected into a new memory DC."""
    header = BITMAPINFOHEADER(
        biSize=C.sizeof(BITMAPINFOHEADER), biWidth=width, biHeight=-height,
        biPlanes=1, biBitCount=32, biCompression=0,
    )
    screen = user.GetDC(None)
    dc = gdi.CreateCompatibleDC(screen)
    user.ReleaseDC(None, screen)
    bits = W.LPVOID()
    handle = gdi.CreateDIBSection(dc, C.byref(header), 0, C.byref(bits), None, 0)
    if not handle:
        gdi.DeleteDC(dc)
        raise C.WinError(C.get_last_error())
    old = gdi.SelectObject(dc, handle)

    def to_image():
        data = C.string_at(bits.value, width * height * 4)
        return Image.frombuffer("RGB", (width, height), data, "raw", "BGRX", 0, 1).copy()

    def release():
        gdi.SelectObject(dc, old)
        gdi.DeleteObject(handle)
        gdi.DeleteDC(dc)

    return dc, to_image, release


def look_active(hwnd):
    """Draw the caption as active without taking the focus from the user's own window."""
    post(hwnd, WM_NCACTIVATE, 1, 0)
    time.sleep(0.3)


def capture_window(hwnd):
    """PrintWindow the whole window, cropped to the visible (DWM) frame."""
    outer = window_rect(hwnd)
    bounds = frame_bounds(hwnd)
    width, height = outer.right - outer.left, outer.bottom - outer.top
    dc, to_image, release = bitmap(width, height)
    try:
        if not user.PrintWindow(hwnd, dc, PW_RENDERFULLCONTENT):
            raise C.WinError(C.get_last_error())
        image = to_image()
    finally:
        release()
    image = image.crop((
        bounds.left - outer.left, bounds.top - outer.top,
        bounds.right - outer.left, bounds.bottom - outer.top,
    ))
    if is_windows_11():
        image = round_corners(image, round(8 * user.GetDpiForWindow(hwnd) / 96))
    return image


def capture_screen(rect, dpi):
    width, height = rect.right - rect.left, rect.bottom - rect.top
    dc, to_image, release = bitmap(width, height)
    screen = user.GetDC(None)
    try:
        if not gdi.BitBlt(dc, 0, 0, width, height, screen, rect.left, rect.top,
                          SRCCOPY | CAPTUREBLT):
            raise C.WinError(C.get_last_error())
        image = to_image()
    finally:
        user.ReleaseDC(None, screen)
        release()
    if is_windows_11():
        image = round_corners(image, round(8 * dpi / 96))
    return image


class RemoteMemory:
    """A buffer inside another process, for list-view messages that take pointers."""

    def __init__(self, pid, size=4096):
        self.size = size
        self.process = kernel.OpenProcess(0x0008 | 0x0010 | 0x0020 | 0x0400, False, pid)
        if not self.process:
            raise C.WinError(C.get_last_error())
        self.address = kernel.VirtualAllocEx(self.process, None, size, 0x3000, 0x04)
        if not self.address:
            kernel.CloseHandle(self.process)
            raise C.WinError(C.get_last_error())

    def write(self, offset, data):
        if not kernel.WriteProcessMemory(
            self.process, self.address + offset, data, len(data), None
        ):
            raise C.WinError(C.get_last_error())

    def read(self, offset, length):
        buffer = C.create_string_buffer(length)
        if not kernel.ReadProcessMemory(
            self.process, self.address + offset, buffer, length, None
        ):
            raise C.WinError(C.get_last_error())
        return buffer.raw

    def close(self):
        kernel.VirtualFreeEx(self.process, self.address, 0, 0x8000)
        kernel.CloseHandle(self.process)


def list_items(listview, pid):
    memory = RemoteMemory(pid)
    try:
        names = []
        text_offset = 512
        for index in range(send(listview, LVM_GETITEMCOUNT)):
            item = LVITEMW(iSubItem=0, pszText=memory.address + text_offset, cchTextMax=256)
            memory.write(0, bytes(item))
            length = send(listview, LVM_GETITEMTEXTW, index, memory.address)
            names.append(memory.read(text_offset, length * 2).decode("utf-16-le"))
        return names
    finally:
        memory.close()


def select_item(listview, pid, index):
    memory = RemoteMemory(pid)
    try:
        state = LVIS_SELECTED | LVIS_FOCUSED
        memory.write(0, bytes(LVITEMW(mask=0x8, state=state, stateMask=state)))
        send(listview, LVM_SETITEMSTATE, index, memory.address)
    finally:
        memory.close()


def work_area():
    rect = W.RECT()
    user.SystemParametersInfoW(0x0030, 0, C.byref(rect), 0)  # SPI_GETWORKAREA
    return rect


# --------------------------------------------------------------------------- the app


class App:
    def __init__(self, package, demo_root):
        self.package = package
        self.exe = package / "gputw-mcp.exe"
        self.cli_exe = package / "gputw-mcp-cli.exe"
        self.demo_root = demo_root
        self.data_dir = Path(os.environ["LOCALAPPDATA"]) / "GPUtw-MCP" / INSTANCE

    @staticmethod
    def env(lang=None):
        env = {key: value for key, value in os.environ.items() if not key.startswith("GPUTW_")}
        env["GPUTW_MCP_INSTANCE"] = INSTANCE
        if lang:
            env["GPUTW_MCP_UI_LANG"] = lang
        return env

    def cli(self, *arguments, stdin=None, check=True):
        options = {"input": stdin} if stdin is not None else {"stdin": subprocess.DEVNULL}
        result = subprocess.run(
            [str(self.cli_exe), "--json", *arguments], env=self.env(), capture_output=True,
            text=True, encoding="utf-8", timeout=60, **options,
        )
        if check and result.returncode != 0:
            raise RuntimeError(
                f"gputw-mcp-cli {' '.join(arguments[:2])} failed: {result.stderr.strip()}"
            )
        return result

    def remove_instance_state(self):
        if self.cli_exe.is_file():
            listing = self.cli("key", "list", check=False)
            if listing.returncode == 0:
                for key in json.loads(listing.stdout)["keys"]:
                    self.cli("key", "remove", key["name"], "--yes", check=False)
        shutil.rmtree(self.data_dir, ignore_errors=True)
        delete_registry_tree(f"Software\\GPUtw-MCP\\Instances\\{INSTANCE}")


def delete_registry_tree(path):
    import winreg

    try:
        key = winreg.OpenKey(winreg.HKEY_CURRENT_USER, path, 0, winreg.KEY_ALL_ACCESS)
    except FileNotFoundError:
        return
    with key:
        while True:
            try:
                child = winreg.EnumKey(key, 0)
            except OSError:
                break
            delete_registry_tree(f"{path}\\{child}")
    winreg.DeleteKey(winreg.HKEY_CURRENT_USER, path)


def kill_tree(process):
    if process.poll() is None:
        subprocess.run(["taskkill", "/F", "/T", "/PID", str(process.pid)],
                       capture_output=True, timeout=30)
    try:
        process.wait(10)
    except subprocess.TimeoutExpired:
        pass


# Starts the launcher as a child of this relay, so the connection list names a typical MCP
# client ("codex.exe", a copy of the bundled Node.js runtime) instead of python.exe.
RELAY = (
    "const c=require('child_process').spawn(process.argv[1],process.argv.slice(2),"
    "{stdio:'inherit'});c.on('exit',k=>process.exit(k??1));"
)


class Session:
    """An MCP client connection: `gputw-mcp.exe --stdio --key <name>` after initialize."""

    def __init__(self, app, relay, lang, key):
        self.process = subprocess.Popen(
            [str(relay), "-e", RELAY, str(app.exe), "--stdio", "--key", key],
            env=app.env(lang), stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=subprocess.PIPE, text=True, encoding="utf-8",
        )
        self.lines = Queue()
        self.errors = []
        threading.Thread(target=self._read, daemon=True).start()
        threading.Thread(
            target=lambda: self.errors.extend(self.process.stderr), daemon=True
        ).start()

    def _read(self):
        for line in self.process.stdout:
            self.lines.put(line)
        self.lines.put(None)

    def initialize(self):
        message = {
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": {"name": "codex-mcp-client", "version": "1.0.0"},
            },
        }
        self.process.stdin.write(json.dumps(message) + "\n")
        self.process.stdin.flush()
        try:
            line = self.lines.get(timeout=60)
        except Empty as error:
            raise RuntimeError("The MCP session did not answer initialize.") from error
        if line is None or "result" not in json.loads(line):
            raise RuntimeError(f"MCP initialize failed: {line!r} {''.join(self.errors)}")
        self.process.stdin.write(
            json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n"
        )
        self.process.stdin.flush()

    def close(self):
        try:
            self.process.stdin.close()
            self.process.wait(TIMEOUT)
        except (OSError, subprocess.TimeoutExpired):
            pass
        kill_tree(self.process)


# --------------------------------------------------------------------------- setup


def prepare_package(source, binaries, target):
    log(f"Copying package {source} -> {target}")
    shutil.copytree(source, target)
    for name in ("gputw-mcp.exe", "gputw-mcp-cli.exe"):
        built = binaries / name
        if not built.is_file():
            raise SystemExit(f"Missing {built}; build the tray crate in release mode first.")
        shutil.copy2(built, target / name)
    relay = target.parent / "codex" / "codex.exe"
    relay.parent.mkdir()
    shutil.copy2(target / "runtime" / "node.exe", relay)
    return relay


def add_demo_keys(app):
    today = dt.date.today()
    keys = [
        ("school", ["--default", "--expires", (today + dt.timedelta(days=61)).isoformat()]),
        ("lab", ["--expires", (today + dt.timedelta(days=10)).isoformat()]),
        ("personal", []),
    ]
    for name, options in keys:
        secret = f"gputw_live_{uuid4().hex}"
        app.cli("key", "add", name, "--stdin", "--no-check", *options, stdin=secret + "\n")
    # Record a recent "valid" answer so neither the manager nor the session probes GPUtw
    # with these fake keys, and mark the 14-day reminder as shown so no balloon pops up.
    path = app.data_dir / "keys.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    now = int(time.time())
    for name, record in data["keys"].items():
        record["checkedAt"] = now
        record["verdict"] = "valid"
        if name == "lab":
            record["reminders"] = ["14d"]
    path.write_text(json.dumps(data), encoding="utf-8")


def add_demo_projects(app, root):
    projects = [root / "my-gpu-project", root / "thesis-experiments"]
    for project in projects:
        project.mkdir()
        (project / "README.md").write_text(f"# {project.name}\n", encoding="utf-8")
        app.cli("skill", "install", str(project))
    app.cli("skill", "pin", str(projects[0]))
    skill_md = projects[1] / ".agents" / "skills" / "gputw" / "SKILL.md"
    with skill_md.open("a", encoding="utf-8") as file:
        file.write("\n<!-- Lab notes: prefer the RTX 4090 queue for long runs. -->\n")


def write_shared_images(out):
    out.mkdir(parents=True, exist_ok=True)
    for name in ("tray-starting", "tray-connected"):
        icon = Image.open(ROOT / "assets" / f"{name}.ico")
        sizes = icon.info.get("sizes") or {icon.size}
        icon.size = (32, 32) if (32, 32) in sizes else max(sizes)
        icon.load()
        icon.convert("RGBA").save(out / f"{name}.png")
    app_icon = Image.open(ROOT / "assets" / "gputw-mcp.png").convert("RGBA")
    if app_icon.width > 256:
        app_icon = app_icon.resize(
            (256, round(app_icon.height * 256 / app_icon.width)), Image.LANCZOS
        )
    app_icon.save(out / "app-icon.png")


# --------------------------------------------------------------------------- capture


def save(image, path):
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path)
    log(f"  wrote {path.relative_to(ROOT)} ({image.width}x{image.height})")


def capture_form(manager, pid, command, path):
    button = user.GetDlgItem(manager, command)
    post(manager, WM_COMMAND, command, button or 0)
    form = wait_for(lambda: next(iter(find_windows("GPUtwMcpForm", pid)), None),
                    f"the dialog opened by control {command}")
    time.sleep(0.8)
    look_active(form)
    save(capture_window(form), path)
    post(form, WM_COMMAND, IDCANCEL, 0)
    wait_for(lambda: not user.IsWindow(form), "the dialog to close")
    time.sleep(0.3)


def capture_manager(app, lang, out):
    user.AllowSetForegroundWindow(0xFFFFFFFF)
    process = subprocess.Popen([str(app.exe)], env=app.env(lang))
    try:
        manager = wait_for(
            lambda: next(iter(find_windows(f"GPUtwMcpManager.{INSTANCE}", process.pid)), None),
            "the manager window",
        )
        user.SetForegroundWindow(manager)
        time.sleep(2.5)  # first refresh of the connection list and the daily check
        listview = user.GetDlgItem(manager, KEY_LIST)
        names = list_items(listview, process.pid)
        log(f"  key list rows: {names}")
        select_item(listview, process.pid, names.index("school"))
        post(listview, WM_SETFOCUS)  # paint the selection in the focused colour
        time.sleep(0.6)
        look_active(manager)
        save(capture_window(manager), out / "manager-keys.png")

        capture_form(manager, process.pid, ADD, out / "dialog-add-key.png")
        capture_form(manager, process.pid, CONNECT, out / "dialog-connect.png")

        send(user.GetDlgItem(manager, TAB), TCM_SETCURFOCUS, 1, 0)
        time.sleep(1.5)
        look_active(manager)
        save(capture_window(manager), out / "manager-skill.png")

        post(manager, WM_CLOSE)
        process.wait(TIMEOUT)
    finally:
        kill_tree(process)


def capture_tray_menu(tray, out):
    pid = window_pid(tray)
    area = work_area()
    x = (area.left + area.right) // 2
    y = (area.top + area.bottom) // 2
    post(tray, TRAY_MESSAGE, (x & 0xFFFF) | ((y & 0xFFFF) << 16), WM_CONTEXTMENU | (1 << 16))
    menu = wait_for(lambda: next(iter(find_windows("#32768", pid)), None), "the tray menu")
    time.sleep(0.8)  # fade-in animation
    try:
        save(capture_screen(window_rect(menu), user.GetDpiForWindow(menu)),
             out / "tray-menu.png")
    finally:
        post(menu, WM_KEYDOWN, VK_ESCAPE, 0)
        try:
            wait_for(lambda: not find_windows("#32768", pid), "the tray menu to close", 3)
        except RuntimeError:
            post(tray, WM_CANCELMODE)
            wait_for(lambda: not find_windows("#32768", pid), "the tray menu to close", 5)


def capture_language(app, relay, lang, out):
    log(f"Capturing {lang}")
    session = Session(app, relay, lang, "school")
    try:
        session.initialize()
        tray = wait_for(
            lambda: next(
                (w for w in find_windows(f"GPUtwMcpTrayWindow.{INSTANCE}", visible=False)
                 if icon_registered(w)),
                None,
            ),
            "the notification-area icon",
        )
        capture_manager(app, lang, out)
        # Test groups stay offline (tray.rs), so the menu has no platform status line.
        time.sleep(0.5)
        capture_tray_menu(tray, out)
    finally:
        session.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--package", type=Path,
                        default=ROOT.parent.parent.parent / "dist" / "GPUtw-MCP"
                        if (ROOT.parent.parent.parent / "dist" / "GPUtw-MCP").is_dir()
                        else ROOT / "dist" / "GPUtw-MCP",
                        help="portable package folder to copy (bundled Node, server, Skill)")
    parser.add_argument("--bin", type=Path, default=ROOT / "tray" / "target" / "release",
                        help="folder with freshly built gputw-mcp.exe and gputw-mcp-cli.exe")
    parser.add_argument("--out", type=Path, default=ROOT / "site" / "public" / "screenshots")
    parser.add_argument("--demo-root", type=Path,
                        default=Path(os.environ["USERPROFILE"]) / "GPUtw-docs-demo",
                        help="temporary folder for the package copy and demo projects; "
                             "its paths appear in the screenshots")
    parser.add_argument("--lang", nargs="+", choices=LANGS, default=list(LANGS))
    args = parser.parse_args()
    if os.name != "nt":
        raise SystemExit("Run this on Windows.")
    if not (args.package / "gputw-mcp.exe").is_file():
        raise SystemExit(f"No package at {args.package}; pass --package.")

    user.SetProcessDpiAwarenessContext(W.HANDLE(-4))  # per-monitor v2
    write_shared_images(args.out)
    log("Wrote shared icon images")

    demo = args.demo_root.resolve()
    if demo.exists():
        if not (demo / DEMO_MARKER).exists():
            raise SystemExit(f"{demo} exists and was not made by this script; pass --demo-root.")
        shutil.rmtree(demo)
    app = App(demo / "GPUtw-MCP", demo)
    try:
        demo.mkdir(parents=True)
        (demo / DEMO_MARKER).write_text("Created by site/scripts/capture-screenshots.py\n")
        relay = prepare_package(args.package, args.bin, app.package)
        app.remove_instance_state()
        add_demo_keys(app)
        add_demo_projects(app, demo)
        for lang in args.lang:
            capture_language(app, relay, lang, args.out / lang)
    finally:
        log("Cleaning up demo state")
        for window in find_windows(f"GPUtwMcpManager.{INSTANCE}", visible=False):
            post(window, WM_CLOSE)
        time.sleep(1)
        app.remove_instance_state()
        for _ in range(10):
            shutil.rmtree(demo, ignore_errors=True)
            if not demo.exists():
                break
            time.sleep(1)
        if demo.exists():
            log(f"Warning: could not remove {demo}")
    log("Done")


if __name__ == "__main__":
    main()
