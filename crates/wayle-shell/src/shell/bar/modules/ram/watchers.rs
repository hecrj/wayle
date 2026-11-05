use std::sync::Arc;

use relm4::ComponentSender;
use wayle_config::schemas::{modules::RamConfig, styling::evaluate_thresholds};
use wayle_sysinfo::SysinfoService;
use wayle_widgets::watch;

use super::{RamModule, helpers::format_label, messages::RamCmd};

pub(super) fn spawn_watchers(
    sender: &ComponentSender<RamModule>,
    config: &RamConfig,
    sysinfo: &Arc<SysinfoService>,
) {
    let format = config.format.clone();
    let zero_pad = config.zero_pad.clone();
    let thresholds = config.thresholds.clone();

    let sysinfo_memory = sysinfo.clone();
    let sysinfo_format = sysinfo.clone();

    let thresholds_watch = thresholds.clone();
    let sysinfo_thresholds = sysinfo.clone();
    watch!(sender, [thresholds_watch.watch()], |out| {
        let mem = sysinfo_thresholds.memory.get();
        let colors = evaluate_thresholds(mem.usage_percent as f64, &thresholds_watch.get());
        let _ = out.send(RamCmd::UpdateThresholdColors(colors));
    });

    watch!(sender, [sysinfo.memory.watch()], |out| {
        let mem = sysinfo_memory.memory.get();
        let label = format_label(&format.get(), zero_pad.get(), &mem);
        let _ = out.send(RamCmd::UpdateLabel(label));

        let colors = evaluate_thresholds(mem.usage_percent as f64, &thresholds.get());
        let _ = out.send(RamCmd::UpdateThresholdColors(colors));
    });

    let format_watch = config.format.clone();
    let zero_pad_format = config.zero_pad.clone();
    watch!(sender, [format_watch.watch()], |out| {
        let mem = sysinfo_format.memory.get();
        let label = format_label(&format_watch.get(), zero_pad_format.get(), &mem);
        let _ = out.send(RamCmd::UpdateLabel(label));
    });

    let zero_pad_watch = config.zero_pad.clone();
    let format_pad = config.format.clone();
    let sysinfo_pad = sysinfo.clone();
    watch!(sender, [zero_pad_watch.watch()], |out| {
        let mem = sysinfo_pad.memory.get();
        let label = format_label(&format_pad.get(), zero_pad_watch.get(), &mem);
        let _ = out.send(RamCmd::UpdateLabel(label));
    });

    let icon_name = config.icon_name.clone();
    watch!(sender, [icon_name.watch()], |out| {
        let _ = out.send(RamCmd::UpdateIcon(icon_name.get().clone()));
    });
}
