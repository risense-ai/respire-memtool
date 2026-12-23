//! 划词悬浮开关的运行时持久化（托盘开关）
//!
//! `config.toml` 的 `[selection] enabled` 仍是默认值；托盘菜单里
//! 「划词悬浮」的开关选择写到 `{app_config_dir}/selection.json`，叠加在
//! `config.toml` 之上并立即生效——重启/开机自启后按最后一次托盘选择恢复，
//! 不再回到 `config.toml` 的默认 `enabled = true`。
//!
//! 写盘失败由调用方记录日志，不阻断当次内存状态切换。

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::config::SelectionConfig;

/// 叠加在 `config.toml` 之上的用户选择
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SelectionChoice {
    /// `Some(bool)` = 托盘最后一次选择；`None` = 跟随 `config.toml`
    pub enabled: Option<bool>,
}

/// 把用户选择叠加到 `config.toml` 的划词配置上（纯函数，便于单测）
pub fn apply(base: &SelectionConfig, choice: &SelectionChoice) -> SelectionConfig {
    let mut cfg = base.clone();
    if let Some(enabled) = choice.enabled {
        cfg.enabled = enabled;
    }
    cfg
}

/// 选择持久化 + 线程安全读写
pub struct SelectionSettings {
    path: PathBuf,
    inner: Mutex<SelectionChoice>,
}

impl SelectionSettings {
    /// 从 `selection.json` 载入（缺失 / 损坏时退回「跟随 config.toml」）
    pub fn load(path: PathBuf) -> Self {
        let choice = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<SelectionChoice>(&s).ok())
            .unwrap_or_default();
        Self {
            path,
            inner: Mutex::new(choice),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn get(&self) -> SelectionChoice {
        self.inner
            .lock()
            .map(|g| g.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }

    pub fn set(&self, choice: SelectionChoice) -> Result<SelectionChoice, String> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("创建设置目录失败：{e}（{}）", dir.display()))?;
        }
        let json = serde_json::to_string_pretty(&choice)
            .map_err(|e| format!("序列化划词设置失败：{e}"))?;
        std::fs::write(&self.path, json)
            .map_err(|e| format!("写入设置失败：{e}（{}）", self.path.display()))?;
        match self.inner.lock() {
            Ok(mut g) => *g = choice.clone(),
            Err(e) => *e.into_inner() = choice.clone(),
        }
        Ok(choice)
    }

    pub fn set_enabled(&self, enabled: bool) -> Result<SelectionChoice, String> {
        self.set(SelectionChoice {
            enabled: Some(enabled),
        })
    }

    /// 生效配置 = config.toml + 用户选择
    pub fn effective(&self, base: &SelectionConfig) -> SelectionConfig {
        apply(base, &self.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture(std::path::PathBuf);

    impl Fixture {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!("memtools-selection-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn file(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_choice_follows_config() {
        let base = SelectionConfig::default();
        assert!(base.enabled);
        let choice = SelectionChoice::default();
        assert_eq!(apply(&base, &choice).enabled, true);

        let disabled = SelectionConfig {
            enabled: false,
            ..base
        };
        assert_eq!(apply(&disabled, &choice).enabled, false);
    }

    #[test]
    fn saved_choice_overrides_config_and_survives_reload() {
        let fx = Fixture::new();
        let path = fx.file("selection.json");
        let base = SelectionConfig::default();
        assert!(base.enabled);

        let settings = SelectionSettings::load(path.clone());
        assert_eq!(settings.effective(&base).enabled, true);
        settings.set_enabled(false).unwrap();
        assert_eq!(settings.effective(&base).enabled, false);

        let reloaded = SelectionSettings::load(path);
        assert_eq!(reloaded.get().enabled, Some(false));
        assert_eq!(reloaded.effective(&base).enabled, false);

        reloaded.set_enabled(true).unwrap();
        let again = SelectionSettings::load(reloaded.path().to_path_buf());
        assert_eq!(again.effective(&base).enabled, true);
    }

    #[test]
    fn corrupt_file_falls_back_to_config() {
        let fx = Fixture::new();
        let path = fx.file("selection.json");
        std::fs::write(&path, "not json").unwrap();
        let settings = SelectionSettings::load(path);
        assert_eq!(settings.get(), SelectionChoice::default());
        assert_eq!(settings.effective(&SelectionConfig::default()).enabled, true);
    }

    #[test]
    fn set_creates_missing_parent_directory() {
        let fx = Fixture::new();
        let path = fx.file("nested").join("selection.json");
        let settings = SelectionSettings::load(path.clone());
        settings.set_enabled(false).unwrap();
        assert!(path.exists());
        assert_eq!(SelectionSettings::load(path).get().enabled, Some(false));
    }
}
