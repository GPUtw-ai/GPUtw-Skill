"""Run with Python 3.10+ inside a Windows session that has an Explorer taskbar."""

import ctypes as C
from ctypes import wintypes as W
from contextlib import ExitStack
import json
import os
from pathlib import Path
from queue import Empty, Queue
import subprocess
import threading
import time
import unittest
from uuid import uuid4


ROOT = Path(__file__).resolve().parents[1]
EXE = Path(os.environ.get("GPUTW_MCP_TEST_EXE", ROOT / "dist/GPUtw-MCP/gputw-mcp.exe"))
TIMEOUT = 12


class NotifyIconIdentifier(C.Structure):
    _fields_ = [
        ("cbSize", W.DWORD),
        ("hWnd", W.HWND),
        ("uID", W.UINT),
        ("guidItem", C.c_ubyte * 16),
    ]


class ProcessEntry(C.Structure):
    _fields_ = [
        ("dwSize", W.DWORD),
        ("cntUsage", W.DWORD),
        ("th32ProcessID", W.DWORD),
        ("th32DefaultHeapID", C.c_size_t),
        ("th32ModuleID", W.DWORD),
        ("cntThreads", W.DWORD),
        ("th32ParentProcessID", W.DWORD),
        ("pcPriClassBase", W.LONG),
        ("dwFlags", W.DWORD),
        ("szExeFile", W.WCHAR * 260),
    ]


if os.name == "nt":
    user = C.WinDLL("user32", use_last_error=True)
    shell = C.WinDLL("shell32", use_last_error=True)
    kernel = C.WinDLL("kernel32", use_last_error=True)
    window_callback = C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)
    user.EnumWindows.argtypes = (window_callback, W.LPARAM)
    user.EnumWindows.restype = W.BOOL
    user.GetClassNameW.argtypes = (W.HWND, W.LPWSTR, C.c_int)
    user.GetWindowThreadProcessId.argtypes = (W.HWND, C.POINTER(W.DWORD))
    user.GetWindowThreadProcessId.restype = W.DWORD
    user.PostMessageW.argtypes = (W.HWND, W.UINT, W.WPARAM, W.LPARAM)
    user.PostMessageW.restype = W.BOOL
    shell.Shell_NotifyIconGetRect.argtypes = (C.POINTER(NotifyIconIdentifier), C.POINTER(W.RECT))
    shell.Shell_NotifyIconGetRect.restype = W.LONG
    kernel.CreateToolhelp32Snapshot.argtypes = (W.DWORD, W.DWORD)
    kernel.CreateToolhelp32Snapshot.restype = W.HANDLE
    kernel.Process32FirstW.argtypes = kernel.Process32NextW.argtypes = (
        W.HANDLE, C.POINTER(ProcessEntry)
    )
    kernel.Process32FirstW.restype = kernel.Process32NextW.restype = W.BOOL
    kernel.CloseHandle.argtypes = (W.HANDLE,)
    kernel.CloseHandle.restype = W.BOOL


def process_snapshot():
    handle = kernel.CreateToolhelp32Snapshot(0x00000002, 0)
    if handle == C.c_void_p(-1).value:
        raise C.WinError(C.get_last_error())
    try:
        entry = ProcessEntry(dwSize=C.sizeof(ProcessEntry))
        process = kernel.Process32FirstW(handle, C.byref(entry))
        while process:
            yield entry.th32ProcessID, entry.th32ParentProcessID, entry.szExeFile
            process = kernel.Process32NextW(handle, C.byref(entry))
    finally:
        kernel.CloseHandle(handle)


def find_windows(class_name):
    found = []

    @window_callback
    def visit(hwnd, _):
        name = C.create_unicode_buffer(256)
        user.GetClassNameW(hwnd, name, len(name))
        if name.value == class_name:
            found.append(hwnd)
        return True

    if not user.EnumWindows(visit, 0):
        raise C.WinError(C.get_last_error())
    return found


def window_owner(window):
    owner = W.DWORD()
    user.GetWindowThreadProcessId(window, C.byref(owner))
    return owner.value


def icon_registered(window):
    identifier = NotifyIconIdentifier(C.sizeof(NotifyIconIdentifier), window, 1)
    return shell.Shell_NotifyIconGetRect(C.byref(identifier), C.byref(W.RECT())) == 0


def wait_for(condition, description):
    deadline = time.monotonic() + TIMEOUT
    while time.monotonic() < deadline:
        if result := condition():
            return result
        time.sleep(0.05)
    raise AssertionError(f"Timed out waiting for {description}.")


class Session:
    def __init__(self, instance):
        env = {key: value for key, value in os.environ.items() if not key.startswith("GPUTW_")}
        env["GPUTW_MCP_INSTANCE"] = instance
        self.process = subprocess.Popen(
            [str(EXE), "--stdio"],
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
        )
        self.errors = []
        self.messages = Queue()
        self.stdout_reader = threading.Thread(target=self.read_output, daemon=True)
        self.stderr_reader = threading.Thread(target=self.read_errors, daemon=True)
        self.stdout_reader.start()
        self.stderr_reader.start()

    def read_output(self):
        for line in self.process.stdout:
            self.messages.put(line)
        self.messages.put(None)

    def read_errors(self):
        self.errors.extend(self.process.stderr)

    def send(self, **message):
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
        self.process.stdin.flush()

    def response(self, request_id):
        try:
            line = self.messages.get(timeout=TIMEOUT)
        except Empty as error:
            raise AssertionError(f"No response for request {request_id}.") from error
        if line is None:
            self.stderr_reader.join(0.5)
            raise AssertionError(
                f"MCP pipe closed before request {request_id} completed. "
                f"stderr: {''.join(self.errors)}"
            )
        message = json.loads(line)
        if message.get("id") != request_id or "result" not in message:
            raise AssertionError(f"Unexpected response for request {request_id}: {message!r}")
        return message["result"]

    def initialize(self):
        self.send(
            id=1,
            method="initialize",
            params={
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "portable-lifecycle-test", "version": "1"},
            },
        )
        result = self.response(1)
        self.send(method="notifications/initialized")
        return result

    def list_tools(self):
        self.send(id=2, method="tools/list")
        return self.response(2)["tools"]

    def node_pid(self):
        return wait_for(
            lambda: next(
                (
                    pid
                    for pid, parent, exe in process_snapshot()
                    if parent == self.process.pid and exe.lower() == "node.exe"
                ),
                None,
            ),
            "the official Node.js child process",
        )

    def wait(self):
        code = self.process.wait(TIMEOUT)
        self.stderr_reader.join(1)
        if code != 0:
            raise AssertionError(f"Launcher exited with code {code}: {''.join(self.errors)}")

    def close(self):
        self.process.stdin.close()
        self.wait()

    def cleanup(self):
        if self.process.poll() is None:
            self.process.kill()
        self.process.wait(TIMEOUT)
        self.stdout_reader.join(1)
        self.stderr_reader.join(1)
        for stream in (self.process.stdin, self.process.stdout, self.process.stderr):
            stream.close()


@unittest.skipUnless(os.name == "nt", "This integration test requires Windows.")
class PortableMcpTests(unittest.TestCase):
    def test_stdio_and_tray_share_lifecycle(self):
        self.assertTrue(EXE.is_file(), f"Portable executable not found at {EXE}")
        upstream = json.loads(EXE.with_name("upstream.json").read_text(encoding="utf-8-sig"))
        instance = f"test-{uuid4().hex}"
        class_name = f"GPUtwMcpTrayWindow.{instance}"

        def tray_window():
            windows = find_windows(class_name)
            self.assertLessEqual(len(windows), 1, "Multiple tray windows were opened.")
            return windows[0] if windows and icon_registered(windows[0]) else None

        def exited(node_pid):
            return all(pid != node_pid for pid, _, _ in process_snapshot())

        with ExitStack() as stack:
            def start():
                session = Session(instance)
                stack.callback(session.cleanup)
                self.assertEqual(session.initialize()["serverInfo"]["version"], upstream["mcpVersion"])
                tools = {tool["name"] for tool in session.list_tools()}
                self.assertIn("list-gpus", tools)
                return session

            first = start()
            first_worker = first.node_pid()
            first_window = wait_for(tray_window, "the first registered tray icon")
            self.assertEqual(window_owner(first_window), first.process.pid)

            second = start()
            second_worker = second.node_pid()
            self.assertEqual(tray_window(), first_window)

            first.close()
            wait_for(lambda: exited(first_worker), "the first worker to exit")
            remaining_window = wait_for(tray_window, "the second client's replacement tray icon")
            self.assertEqual(window_owner(remaining_window), second.process.pid)
            self.assertIn("list-gpus", {tool["name"] for tool in second.list_tools()})

            second.close()
            wait_for(lambda: exited(second_worker), "the last worker to exit")
            wait_for(lambda: not find_windows(class_name), "the tray window to close")
            self.assertFalse(icon_registered(remaining_window))

            first = start()
            second = start()
            workers = [first.node_pid(), second.node_pid()]
            closing_window = wait_for(tray_window, "the reopened tray icon")
            if not user.PostMessageW(closing_window, 0x0010, 0, 0):
                raise C.WinError(C.get_last_error())
            for session, worker in zip((first, second), workers):
                session.wait()
                wait_for(lambda: exited(worker), "the worker to exit after closing the tray")
            wait_for(lambda: not find_windows(class_name), "the closed tray to disappear")
            self.assertFalse(icon_registered(closing_window))

            reopened = start()
            wait_for(tray_window, "a new tray icon after opening MCP again")
            reopened.close()
            wait_for(lambda: not find_windows(class_name), "the reopened tray to close")


if __name__ == "__main__":
    unittest.main()
