use super::*;

/// Also on a computer without Bluetooth, because not every battery needs it.
pub fn show(l: &mut List) {
    let status = &l.ui.st.cfg.status;
    l.toggle(tr("Batteries of devices"), "", status.devices, |c| c.status.devices ^= true);
    if status.devices {
        l.toggle(tr("Show percentages"), "", status.device_percent, |c| c.status.device_percent ^= true);
    }
}
