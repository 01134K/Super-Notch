//! Files: shelf icons, sharing with AirDrop, and the system's Save and Open
//! panels.

use std::path::{Path, PathBuf};

use objc2::{rc::Retained, AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSModalResponseOK, NSOpenPanel, NSSavePanel, NSSharingService,
    NSSharingServiceNameSendViaAirDrop, NSWorkspace,
};
use objc2_foundation::{NSArray, NSDictionary, NSPoint, NSRect, NSSize, NSString, NSURL};

/// The Finder icon of a file as PNG, `size` points square at 2×.
pub fn icon_png(path: &Path, size: f64) -> Option<Vec<u8>> {
    let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(&path.to_string_lossy()));
    let mut rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(size * 2.0, size * 2.0));
    let cg = unsafe { image.CGImageForProposedRect_context_hints(&mut rect, None, None) }?;
    let rep = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &cg);
    let data = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
    Some(data.to_vec())
}

/// Opens the AirDrop sheet for `paths`. Returns false if AirDrop is
/// unavailable (e.g. Wi-Fi is off).
pub fn airdrop(paths: &[&Path], _mtm: MainThreadMarker) -> bool {
    let Some(service) = NSSharingService::sharingServiceNamed(unsafe { NSSharingServiceNameSendViaAirDrop }) else {
        return false;
    };
    let urls: Vec<Retained<NSURL>> = paths
        .iter()
        .map(|p| NSURL::fileURLWithPath(&NSString::from_str(&p.to_string_lossy())))
        .collect();
    let items = NSArray::from_retained_slice(&urls);
    let items: &NSArray = unsafe { &*(&*items as *const NSArray<NSURL> as *const NSArray) };
    if !unsafe { service.canPerformWithItems(Some(items)) } {
        return false;
    }
    unsafe { service.performWithItems(items) };
    true
}

/// Asks where to save a file, suggesting `name`. `None` if cancelled.
pub fn save_panel(name: &str, mtm: MainThreadMarker) -> Option<PathBuf> {
    let panel = NSSavePanel::savePanel(mtm);
    panel.setNameFieldStringValue(&NSString::from_str(name));
    panel.setCanCreateDirectories(true);
    (panel.runModal() == NSModalResponseOK).then(|| panel.URL()).flatten()?.path().map(|p| PathBuf::from(p.to_string()))
}

/// Asks for one file to open. `None` if cancelled.
pub fn open_panel(mtm: MainThreadMarker) -> Option<PathBuf> {
    let panel = NSOpenPanel::openPanel(mtm);
    panel.setCanChooseDirectories(false);
    panel.setAllowsMultipleSelection(false);
    if panel.runModal() != NSModalResponseOK {
        return None;
    }
    panel.URLs().iter().next()?.path().map(|p| PathBuf::from(p.to_string()))
}

/// Where the app with `bundle_id` (e.g. `org.mozilla.firefox`) is installed.
pub fn app_path(bundle_id: &str) -> Option<PathBuf> {
    let url = NSWorkspace::sharedWorkspace().URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))?;
    url.path().map(|p| PathBuf::from(p.to_string()))
}
