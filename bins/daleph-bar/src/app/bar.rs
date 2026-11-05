use crate::animation::Animator;
use crate::config::BarConfig;
use crate::modules::{Clock, Module, SystemModule, TrayModule, Workspaces};
use crate::Message;
use std::cell::Cell;
use std::collections::HashSet;

pub type ModuleZone = Vec<Box<dyn Module>>;
pub type BarZones = (ModuleZone, ModuleZone, ModuleZone);

pub struct BarState {
    pub window_id: Cell<Option<iced::window::Id>>,
    pub monitor_id: u32,
    pub monitor_name: Option<String>,
    pub left: ModuleZone,
    pub center: ModuleZone,
    pub right: ModuleZone,
    pub anim: Animator,
}

impl BarState {
    pub fn new(monitor_id: u32, monitor_name: Option<String>, config: &BarConfig) -> Self {
        let (left, center, right) = build_bar_zones(monitor_id, monitor_name.as_deref(), config);
        Self::finish(monitor_id, monitor_name, left, center, right)
    }

    pub fn new_with_state(
        monitor_id: u32,
        monitor_name: Option<String>,
        active_workspace: Option<u32>,
        occupied: &HashSet<u32>,
        config: &BarConfig,
    ) -> Self {
        let (left, center, right) = build_bar_zones_with_state(
            monitor_id,
            monitor_name.as_deref(),
            active_workspace,
            Some(occupied),
            config,
        );
        Self::finish(monitor_id, monitor_name, left, center, right)
    }

    fn finish(
        monitor_id: u32,
        monitor_name: Option<String>,
        left: ModuleZone,
        center: ModuleZone,
        right: ModuleZone,
    ) -> Self {
        let mut anim = Animator::default();
        sync_modules_anim(&left, &center, &right, &mut anim, true);

        Self {
            window_id: Cell::new(None),
            monitor_id,
            monitor_name,
            left,
            center,
            right,
            anim,
        }
    }

    pub fn dispatch(&mut self, msg: &Message) -> bool {
        let mut changed = false;
        for module in self
            .left
            .iter_mut()
            .chain(self.center.iter_mut())
            .chain(self.right.iter_mut())
        {
            if module.update(msg) {
                module.sync_animations(&mut self.anim, false);
                changed = true;
            }
        }
        changed
    }

    pub fn sync_all_animations(&mut self, immediate: bool) {
        sync_modules_anim(
            &self.left,
            &self.center,
            &self.right,
            &mut self.anim,
            immediate,
        );
    }
}

pub fn build_bar_zones(
    monitor_id: u32,
    monitor_name: Option<&str>,
    config: &BarConfig,
) -> BarZones {
    build_bar_zones_with_state(monitor_id, monitor_name, None, None, config)
}

pub fn build_bar_zones_with_state(
    monitor_id: u32,
    monitor_name: Option<&str>,
    active_workspace: Option<u32>,
    occupied: Option<&HashSet<u32>>,
    config: &BarConfig,
) -> BarZones {
    let zone = |names: &[String]| {
        build_modules(
            names,
            monitor_id,
            monitor_name,
            active_workspace,
            occupied,
            config,
        )
    };
    (
        zone(&config.left),
        zone(&config.center),
        zone(&config.right),
    )
}

pub fn sync_modules_anim(
    left: &[Box<dyn Module>],
    center: &[Box<dyn Module>],
    right: &[Box<dyn Module>],
    anim: &mut Animator,
    immediate: bool,
) {
    for module in left.iter().chain(center.iter()).chain(right.iter()) {
        module.sync_animations(anim, immediate);
    }
}

fn build_modules(
    names: &[String],
    monitor_id: u32,
    monitor_name: Option<&str>,
    active_workspace: Option<u32>,
    occupied: Option<&HashSet<u32>>,
    config: &BarConfig,
) -> Vec<Box<dyn Module>> {
    names
        .iter()
        .filter_map(|name| match name.as_str() {
            "clock" => Some(Box::new(Clock::new()) as Box<dyn Module>),
            "tray" => Some(Box::new(TrayModule::new()) as Box<dyn Module>),
            "system" | "wifi" => Some(Box::new(SystemModule::new()) as Box<dyn Module>),
            "workspaces" => Some(build_workspaces_module(
                monitor_id,
                monitor_name,
                active_workspace,
                occupied,
                config,
            )),
            other => {
                eprintln!("daleph-bar: unknown module \"{other}\" in bar.jsonc, skipping");
                None
            }
        })
        .collect()
}

fn build_workspaces_module(
    monitor_id: u32,
    monitor_name: Option<&str>,
    active_workspace: Option<u32>,
    occupied: Option<&HashSet<u32>>,
    config: &BarConfig,
) -> Box<dyn Module> {
    let ws = match occupied {
        Some(occ) => Workspaces::new_with_state(
            monitor_id,
            monitor_name,
            active_workspace,
            occ,
            config.workspaces_per_monitor,
            config.split_workspaces,
        ),
        None => Workspaces::new(
            monitor_id,
            monitor_name,
            config.workspaces_per_monitor,
            config.split_workspaces,
        ),
    };
    Box::new(ws)
}
