use super::*;

pub(super) fn install(idx: Vec<usize>, reconfigure: bool, say: &mut impl FnMut(&str)) -> i32 {
    // one that fails or is already there does not stop the rest
    let mut failed = false;
    let mut startup = ShellStartup::default();
    for i in idx {
        if (PLUGINS[i].installed)() && !(PLUGINS[i].name == "wintools" && reconfigure) {
            say(&trf!("installer.is_already_installed", PLUGINS[i].name));
            continue;
        }
        match install_step(i, &mut startup) {
            Ok(m) => say(&m),
            Err(e) => {
                failed = true;
                say(&trf!("installer.error", PLUGINS[i].name, e));
            }
        }
    }
    startup.finish();
    if failed { 1 } else { 0 }
}
