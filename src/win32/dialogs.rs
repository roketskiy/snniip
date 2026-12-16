//! Native Windows folder picker and PNG save dialogs via COM Shell Item Dialogs.

use std::path::Path;
use std::path::PathBuf;

use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::Win32::System::Com::CoCreateInstance;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::FOS_FORCEFILESYSTEM;
use windows::Win32::UI::Shell::FOS_OVERWRITEPROMPT;
use windows::Win32::UI::Shell::FOS_PATHMUSTEXIST;
use windows::Win32::UI::Shell::FOS_PICKFOLDERS;
use windows::Win32::UI::Shell::FileOpenDialog;
use windows::Win32::UI::Shell::FileSaveDialog;
use windows::Win32::UI::Shell::IFileOpenDialog;
use windows::Win32::UI::Shell::IFileSaveDialog;
use windows::Win32::UI::Shell::IShellItem;
use windows::Win32::UI::Shell::SHCreateItemFromParsingName;
use windows::Win32::UI::Shell::SIGDN_FILESYSPATH;
use windows::core::HSTRING;
use windows::core::PCWSTR;
use windows::core::w;

use crate::config::Language;
use crate::i18n::pick;

/// Opens the native folder selection dialog and returns the chosen path, or `None` if cancelled.
pub fn pick_folder(
    owner: HWND,
    initial_dir: &Path,
    language: Language,
) -> Result<Option<PathBuf>, String> {
    // SAFETY: Creates and drives an `IFileOpenDialog` instance on a COM STA thread.
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)
            .map_err(|err| format!("CoCreateInstance(FileOpenDialog) failed: {err}"))?;
        let options = dialog
            .GetOptions()
            .map_err(|err| format!("GetOptions failed: {err}"))?;
        dialog
            .SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
            .map_err(|err| format!("SetOptions failed: {err}"))?;
        let title_w = HSTRING::from(pick(
            language,
            "选择截图默认保存文件夹",
            "Choose Default Screenshot Folder",
        ));
        dialog
            .SetTitle(PCWSTR(title_w.as_ptr()))
            .map_err(|err| format!("SetTitle failed: {err}"))?;

        let folder_wide = HSTRING::from(initial_dir.as_os_str());
        if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(&folder_wide, None) {
            let _ = dialog.SetFolder(&item);
        }

        if let Err(err) = dialog.Show(Some(owner)) {
            if err.code() == ERROR_CANCELLED.to_hresult() {
                return Ok(None);
            }
            return Err(format!("Folder dialog Show failed: {err}"));
        }

        let item = dialog
            .GetResult()
            .map_err(|err| format!("GetResult failed: {err}"))?;
        let raw_path = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|err| format!("GetDisplayName failed: {err}"))?;
        let path_str = raw_path.to_string().unwrap_or_default();
        CoTaskMemFree(Some(raw_path.0.cast()));
        if path_str.is_empty() {
            Ok(None)
        } else {
            Ok(Some(PathBuf::from(path_str)))
        }
    }
}

/// Opens the native "Save As PNG" dialog and returns the selected path, or `None` if cancelled.
pub fn save_png_dialog(
    owner: HWND,
    initial_dir: &Path,
    default_filename: &str,
    language: Language,
) -> Result<Option<PathBuf>, String> {
    // SAFETY: Creates and drives an `IFileSaveDialog` instance on a COM STA thread.
    unsafe {
        let dialog: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_ALL)
            .map_err(|err| format!("CoCreateInstance(FileSaveDialog) failed: {err}"))?;
        let options = dialog
            .GetOptions()
            .map_err(|err| format!("GetOptions failed: {err}"))?;
        dialog
            .SetOptions(options | FOS_OVERWRITEPROMPT | FOS_FORCEFILESYSTEM)
            .map_err(|err| format!("SetOptions failed: {err}"))?;

        let filter_name = HSTRING::from(pick(language, "PNG 图片 (*.png)", "PNG Image (*.png)"));
        let filter = [COMDLG_FILTERSPEC {
            pszName: PCWSTR(filter_name.as_ptr()),
            pszSpec: w!("*.png"),
        }];
        dialog
            .SetFileTypes(&filter)
            .map_err(|err| format!("SetFileTypes failed: {err}"))?;
        dialog
            .SetDefaultExtension(w!("png"))
            .map_err(|err| format!("SetDefaultExtension failed: {err}"))?;

        let name_wide = HSTRING::from(default_filename);
        let _ = dialog.SetFileName(PCWSTR(name_wide.as_ptr()));

        let folder_wide = HSTRING::from(initial_dir.as_os_str());
        if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(&folder_wide, None) {
            let _ = dialog.SetFolder(&item);
        }

        if let Err(err) = dialog.Show(Some(owner)) {
            if err.code() == ERROR_CANCELLED.to_hresult() {
                return Ok(None);
            }
            return Err(format!("Save dialog Show failed: {err}"));
        }

        let item = dialog
            .GetResult()
            .map_err(|err| format!("GetResult failed: {err}"))?;
        let raw_path = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|err| format!("GetDisplayName failed: {err}"))?;
        let path_str = raw_path.to_string().unwrap_or_default();
        CoTaskMemFree(Some(raw_path.0.cast()));
        if path_str.is_empty() {
            Ok(None)
        } else {
            Ok(Some(PathBuf::from(path_str)))
        }
    }
}
