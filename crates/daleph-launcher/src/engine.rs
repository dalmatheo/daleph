use crate::actions::run_shell_action;
use crate::extensions::{match_char_prefix, match_word_prefix, query_calc_mode, query_word_ext};
use crate::{
    apps, clipboard, wallpapers, web, AppsExtension, CalcExtension, ClipItem, ClipboardExtension,
    Entry, EntryAction, Extension, LauncherConfig, LauncherMode, ScriptExtension,
    WallpaperExtension, WallpaperItem, WebSearchExtension,
};
use std::path::PathBuf;

pub struct LauncherEngine {
    pub config: LauncherConfig,
    pub apps: AppsExtension,
    pub calc: Option<CalcExtension>,
    pub clipboard: Option<ClipboardExtension>,
    pub web: Option<WebSearchExtension>,
    pub wallpapers: Option<WallpaperExtension>,
    pub custom: Vec<ScriptExtension>,
}

impl LauncherEngine {
    pub fn load(
        config: LauncherConfig,
        load_clipboard_now: bool,
        load_wallpapers_now: bool,
    ) -> Self {
        let apps = AppsExtension::new(apps::load_cached_desktop_apps(), apps::load_history());
        let calc = config
            .enable_calculator
            .then(|| CalcExtension::new(config.calc_prefix.clone()));
        let clipboard = load_clipboard_ext(&config, load_clipboard_now);
        let web = config.enable_web_search.then(|| {
            WebSearchExtension::new(config.web_prefix.clone(), config.web_engines.clone())
        });
        let wallpapers = WallpaperExtension::load_from_config(&config, load_wallpapers_now);
        let custom = load_custom(&config);
        Self {
            config,
            apps,
            calc,
            clipboard,
            web,
            wallpapers,
            custom,
        }
    }

    pub fn set_clipboard_items(&mut self, items: Vec<ClipItem>) {
        if let Some(clip) = &mut self.clipboard {
            clip.set_items(items);
        }
    }

    pub fn set_wallpaper_data(
        &mut self,
        dir: PathBuf,
        items: Vec<WallpaperItem>,
        monitors: Vec<String>,
    ) {
        if let Some(wp) = &mut self.wallpapers {
            wp.set_data(dir, items, monitors);
        }
    }

    pub fn cycle_wallpaper_target(&mut self) {
        if let Some(wp) = &mut self.wallpapers {
            wp.cycle_target();
        }
    }

    pub fn reload_clipboard(&mut self) {
        if let Some(clip) = &mut self.clipboard {
            clip.set_items(clipboard::load_entries());
        }
    }

    pub fn delete_clipboard_entry(&mut self, raw_line: &str) -> Result<(), String> {
        clipboard::delete_entry(raw_line)?;
        if let Some(clip) = &mut self.clipboard {
            clip.remove_raw_line(raw_line);
        }
        Ok(())
    }

    pub fn wipe_clipboard(&mut self) -> Result<(), String> {
        clipboard::wipe_history()?;
        if let Some(clip) = &mut self.clipboard {
            clip.clear();
        }
        Ok(())
    }

    pub fn query(&self, mode: LauncherMode, raw_input: &str) -> Vec<Entry> {
        let mut entries = match mode {
            LauncherMode::Apps => self.apps.query(raw_input, true),
            LauncherMode::Calc => query_calc_mode(self.calc.as_ref(), raw_input),
            LauncherMode::Clipboard => query_word_ext(self.clipboard.as_ref(), raw_input),
            LauncherMode::Web => query_word_ext(self.web.as_ref(), raw_input),
            LauncherMode::Wallpapers => query_word_ext(self.wallpapers.as_ref(), raw_input),
            LauncherMode::Custom(idx) => query_word_ext(self.custom.get(idx), raw_input),
            LauncherMode::All => self.query_all(raw_input),
        };
        entries.truncate(self.config.max_results.max(8));
        entries
    }

    fn query_all(&self, raw_input: &str) -> Vec<Entry> {
        let trimmed = raw_input.trim_start();
        if let Some(prefixed) = self.query_prefixed(trimmed) {
            return prefixed;
        }
        self.query_combined(trimmed)
    }

    fn query_prefixed(&self, trimmed: &str) -> Option<Vec<Entry>> {
        if let Some(res) = match_char_prefix(self.calc.as_ref(), trimmed) {
            return Some(res);
        }
        if let Some(res) = match_word_prefix(self.clipboard.as_ref(), trimmed) {
            return Some(res);
        }
        if let Some(res) = self.match_web_prefix(trimmed) {
            return Some(res);
        }
        if let Some(res) = match_word_prefix(self.wallpapers.as_ref(), trimmed) {
            return Some(res);
        }
        self.custom
            .iter()
            .find_map(|ext| match_word_prefix(Some(ext), trimmed))
    }

    fn match_web_prefix(&self, trimmed: &str) -> Option<Vec<Entry>> {
        let web = self.web.as_ref()?;
        if let Some(res) = match_word_prefix(Some(web), trimmed) {
            return Some(res);
        }
        trimmed
            .strip_prefix('?')
            .map(|rest| web.query(rest.trim_start(), true))
    }

    fn query_combined(&self, trimmed: &str) -> Vec<Entry> {
        let mut results = Vec::new();
        if let Some(calc) = &self.calc {
            results.extend(calc.query(trimmed, false));
        }
        results.extend(self.apps.query(trimmed, false));
        results.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
        });
        results
    }

    pub fn execute(&mut self, action: &EntryAction) -> Result<(), String> {
        match action {
            EntryAction::LaunchDesktop {
                app_id,
                exec,
                terminal,
                working_dir,
            } => {
                apps::record_launch(app_id, self.apps.history_mut());
                apps::launch_desktop(exec, *terminal, working_dir.as_deref())
            }
            EntryAction::CopyText(text) => clipboard::copy_plain_text(text),
            EntryAction::CliphistCopy(raw_line) => clipboard::copy_cliphist_entry(raw_line),
            EntryAction::OpenUrl(url) => web::open_url(url),
            EntryAction::SetWallpaper { .. }
            | EntryAction::SetRandomWallpaper { .. }
            | EntryAction::SetRandomWallpapersPerMonitor => {
                wallpapers::execute_wallpaper_action(action, &self.config)
            }
            EntryAction::RunShell {
                command,
                copy_output,
            } => run_shell_action(command, *copy_output),
        }
    }
}

fn load_clipboard_ext(config: &LauncherConfig, load_now: bool) -> Option<ClipboardExtension> {
    config.enable_clipboard.then(|| {
        let items = if load_now {
            clipboard::load_entries()
        } else {
            Vec::new()
        };
        ClipboardExtension::new(config.clipboard_prefix.clone(), items)
    })
}

fn load_custom(config: &LauncherConfig) -> Vec<ScriptExtension> {
    config
        .extensions
        .iter()
        .cloned()
        .map(ScriptExtension::load)
        .collect()
}
