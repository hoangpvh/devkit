use std::sync::mpsc;
use std::thread;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, HHOOK, HOOKPROC, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, WINDOWS_HOOK_ID, WM_QUIT,
};

/// Windows calls low-level hooks through the message loop of the thread that installed them, and
/// silently drops hooks that answer slowly, so they get a thread that does nothing else.
pub struct HookThread {
    id: u32,
}

impl HookThread {
    pub fn start(
        hooks: &'static [(WINDOWS_HOOK_ID, HOOKPROC)],
        before: impl FnOnce() + Send + 'static,
    ) -> Option<Self> {
        let (sender, started) = mpsc::channel();
        thread::spawn(move || {
            before();
            let mut message = MSG::default();
            // Creates this thread's message queue, so a stop right after the start is not lost.
            let _ = unsafe { PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE) };
            let installed = install(hooks);
            let id = (installed.len() == hooks.len()).then(|| unsafe { GetCurrentThreadId() });
            let _ = sender.send(id);
            if id.is_some() {
                while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {}
            }
            for hook in installed {
                let _ = unsafe { UnhookWindowsHookEx(hook) };
            }
        });
        started.recv().ok().flatten().map(|id| Self { id })
    }

    pub fn stop(self) {
        let _ = unsafe { PostThreadMessageW(self.id, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

fn install(hooks: &[(WINDOWS_HOOK_ID, HOOKPROC)]) -> Vec<HHOOK> {
    let module = unsafe { GetModuleHandleW(None) }.ok().map(Into::into);
    hooks.iter().filter_map(|(kind, hook)| unsafe { SetWindowsHookExW(*kind, *hook, module, 0) }.ok()).collect()
}
