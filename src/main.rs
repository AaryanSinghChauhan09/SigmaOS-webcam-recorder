//! sigmaos-webcam-recorder — SigmaOS webcam recorder CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_webcam_recorder::WebcamRecorder`.
//! Camera/format/state persists as JSON under `$XDG_STATE_HOME/sigmaos/webcam-recorder.json`.

use serde::{Deserialize, Serialize};
use sigmaos_webcam_recorder::{CameraDevice, RecordState, VideoFormat, WebcamRecorder};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Default)]
struct State {
    camera: Option<CameraDevice>,
    format: Option<VideoFormat>,
    state: Option<RecordState>,
    segment_secs: u64,
}

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/webcam-recorder.json")
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn load() -> WebcamRecorder {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(s) = serde_json::from_str::<State>(&text) {
            let state = s.state.unwrap_or(RecordState::Idle);
            return WebcamRecorder::restore(s.camera, s.format, state, s.segment_secs);
        }
    }
    WebcamRecorder::new()
}

fn save(r: &WebcamRecorder) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let (camera, format, state, segment_secs) = r.snapshot();
    let s = State {
        camera,
        format,
        state: Some(state),
        segment_secs,
    };
    let text = serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-webcam-recorder <command> [args]");
    eprintln!("commands:");
    eprintln!("  attach <device-node> <name>       attach a camera (e.g. /dev/video0 'USB Cam')");
    eprintln!("  format <min-fps>                  select best format at >= fps");
    eprintln!("  start                              begin recording");
    eprintln!("  pause                              pause recording");
    eprintln!("  resume                             resume recording");
    eprintln!("  stop                               stop recording");
    eprintln!("  segment <secs>                     set segment rotation seconds");
    eprintln!("  status                             recorder state + elapsed");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut rec = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "attach" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-webcam-recorder attach <device-node> <name>".into());
                }
                if !WebcamRecorder::is_valid_camera(&CameraDevice::new(&args[1], &args[2])) {
                    return Err(format!("invalid camera device '{}'", args[1]));
                }
                rec.attach_camera(CameraDevice::new(&args[1], &args[2]));
                save(&rec)?;
                println!("attached camera '{}' ({})", args[2], args[1]);
            }
            "format" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-webcam-recorder format <min-fps>".into());
                }
                let fps: u32 = args[1].parse().map_err(|_| "invalid fps".to_string())?;
                match rec.select_format(fps) {
                    Some(f) => {
                        save(&rec)?;
                        println!(
                            "selected {}x{}@{}fps {:?}",
                            f.width, f.height, f.fps, f.format
                        );
                    }
                    None => return Err("no camera attached or no format meets fps".into()),
                }
            }
            "start" => {
                if rec.start(now_unix()) {
                    save(&rec)?;
                    println!("recording started");
                } else {
                    return Err("cannot start: no camera/format or already recording".into());
                }
            }
            "pause" => {
                if rec.pause() {
                    save(&rec)?;
                    println!("paused");
                } else {
                    return Err("not recording".into());
                }
            }
            "resume" => {
                if rec.resume(now_unix()) {
                    save(&rec)?;
                    println!("resumed");
                } else {
                    return Err("not paused".into());
                }
            }
            "stop" => {
                rec.stop();
                save(&rec)?;
                println!("stopped");
            }
            "segment" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-webcam-recorder segment <secs>".into());
                }
                let secs: u64 = args[1].parse().map_err(|_| "invalid secs".to_string())?;
                rec.set_segment_secs(secs);
                save(&rec)?;
                println!("segment rotation: {}s", secs);
            }
            "status" => {
                println!("state: {:?}", rec.state());
                println!("elapsed: {}s", rec.elapsed(now_unix()));
                println!("state-file: {}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-webcam-recorder: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
