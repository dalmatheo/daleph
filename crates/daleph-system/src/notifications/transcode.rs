use std::path::Path;
use std::process::Stdio;
use tokio::process::Command as TokioCommand;

use super::media::{media_cache_dir, next_media_seq};
use super::types::NotificationMedia;

fn collect_sorted_pngs(dir: &Path) -> Vec<String> {
    let mut frames: Vec<String> = std::fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("png"))
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    frames.sort();
    frames
}

async fn run_ffmpeg_frames(input_path: &Path, frames_dir: &Path, max_w: u32, max_h: u32) -> bool {
    let vf = format!(
        "fps=10,scale='min({max_w},iw)':'min({max_h},ih)':force_original_aspect_ratio=decrease:flags=fast_bilinear"
    );
    TokioCommand::new("ffmpeg")
        .args(["-v", "error", "-y", "-t", "2.0", "-i"])
        .arg(input_path)
        .args(["-vf", &vf, "-frames:v", "18", "-compression_level", "1"])
        .arg(frames_dir.join("f%02d.png"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|s| s.success())
}

fn finalize_animated_frames(
    id: u32,
    seq: u64,
    dir: &Path,
    frames_dir: &Path,
) -> Option<NotificationMedia> {
    let frames = collect_sorted_pngs(frames_dir);
    if frames.len() >= 2 {
        return Some(NotificationMedia::AnimatedFrames {
            dir: frames_dir.to_string_lossy().into_owned(),
            frames,
            frame_ms: 100,
        });
    }
    let single = frames.into_iter().next()?;
    let flat = dir.join(format!("notif-{id}-{seq}.png"));
    std::fs::rename(&single, &flat).ok()?;
    let _ = std::fs::remove_dir_all(frames_dir);
    Some(NotificationMedia::TempFile(
        flat.to_string_lossy().into_owned(),
    ))
}

async fn run_magick_frames(input_path: &Path, frames_dir: &Path, max_w: u32, max_h: u32) -> bool {
    let spec = format!("{}[0-23]", input_path.display());
    let resize_arg = format!("{max_w}x{max_h}>");
    TokioCommand::new("magick")
        .args([&spec, "-coalesce", "-resize", &resize_arg])
        .arg(frames_dir.join("f%02d.png"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|s| s.success())
}

async fn transcode_animated_frames(
    id: u32,
    seq: u64,
    dir: &Path,
    input_path: &Path,
    max_w: u32,
    max_h: u32,
) -> Option<NotificationMedia> {
    let frames_dir = dir.join(format!("notif-{id}-{seq}-frames"));
    std::fs::create_dir_all(&frames_dir).ok()?;
    if run_ffmpeg_frames(input_path, &frames_dir, max_w, max_h).await
        || run_magick_frames(input_path, &frames_dir, max_w, max_h).await
    {
        if let Some(media) = finalize_animated_frames(id, seq, dir, &frames_dir) {
            return Some(media);
        }
    }
    let _ = std::fs::remove_dir_all(&frames_dir);
    None
}

async fn run_ffmpeg_single_png(input_path: &Path, out_png: &Path, max_w: u32, max_h: u32) -> bool {
    let vf =
        format!("scale='min({max_w},iw)':'min({max_h},ih)':force_original_aspect_ratio=decrease");
    TokioCommand::new("ffmpeg")
        .args(["-v", "error", "-y", "-i"])
        .arg(input_path)
        .args(["-vf", &vf, "-vframes", "1"])
        .arg(out_png)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|s| s.success())
        && out_png.is_file()
}

async fn run_magick_single_png(input_path: &Path, out_png: &Path, max_w: u32, max_h: u32) -> bool {
    let first_frame = format!("{}[0]", input_path.display());
    let resize_arg = format!("{max_w}x{max_h}>");
    TokioCommand::new("magick")
        .args([&first_frame, "-resize", &resize_arg])
        .arg(out_png)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|s| s.success())
        && out_png.is_file()
}

pub(super) async fn transcode_to_frames_or_png(
    id: u32,
    input_path: &Path,
    max_w: u32,
    max_h: u32,
    animate: bool,
) -> Option<NotificationMedia> {
    let dir = media_cache_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let seq = next_media_seq();
    if animate {
        if let Some(m) = transcode_animated_frames(id, seq, &dir, input_path, max_w, max_h).await {
            return Some(m);
        }
    }
    let out_png = dir.join(format!("notif-{id}-{seq}.png"));
    let ok = run_ffmpeg_single_png(input_path, &out_png, max_w, max_h).await
        || run_magick_single_png(input_path, &out_png, max_w, max_h).await;
    if ok {
        return Some(NotificationMedia::TempFile(
            out_png.to_string_lossy().into_owned(),
        ));
    }
    let _ = std::fs::remove_file(&out_png);
    None
}
