// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-deskland <command>");
        eprintln!("commands: create focus close minimize maximize restore snap-left snap-right list launch");
        return Ok(());
    }

    let mut deskland =
        sigmaos_deskland::Deskland::new(1920, 1080, sigmaos_deskland::DesktopTheme::SovereignDark);

    match args[0].as_str() {
        "create" => {
            if args.len() < 4 {
                return Err(
                    "usage: sigmaos-deskland create <title> <app_id> <width> <height>".into(),
                );
            }
            let rect =
                sigmaos_deskland::WindowRect::new(100, 100, args[3].parse()?, args[4].parse()?)?;
            let id = deskland.wm.create_window(&args[1], &args[2], rect);
            println!("window created with id: {}", id);
        }
        "focus" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-deskland focus <window_id>".into());
            }
            let id = args[1].parse()?;
            deskland.wm.focus_window(id)?;
            println!("window {} focused", id);
        }
        "close" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-deskland close <window_id>".into());
            }
            let id = args[1].parse()?;
            deskland.wm.close_window(id)?;
            println!("window {} closed", id);
        }
        "minimize" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-deskland minimize <window_id>".into());
            }
            let id = args[1].parse()?;
            deskland.wm.minimize_window(id)?;
            println!("window {} minimized", id);
        }
        "maximize" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-deskland maximize <window_id>".into());
            }
            let id = args[1].parse()?;
            deskland.wm.maximize_window(id)?;
            println!("window {} maximized", id);
        }
        "restore" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-deskland restore <window_id>".into());
            }
            let id = args[1].parse()?;
            deskland.wm.restore_window(id)?;
            println!("window {} restored", id);
        }
        "snap-left" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-deskland snap-left <window_id>".into());
            }
            let id = args[1].parse()?;
            deskland.wm.snap_left(id)?;
            println!("window {} snapped left", id);
        }
        "snap-right" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-deskland snap-right <window_id>".into());
            }
            let id = args[1].parse()?;
            deskland.wm.snap_right(id)?;
            println!("window {} snapped right", id);
        }
        "list" => {
            for win in deskland.wm.windows() {
                println!(
                    "{}: {} ({:?}) - focused: {}",
                    win.id, win.title, win.state, win.focused
                );
            }
        }
        "launch" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-deskland launch <app_id>".into());
            }
            let id = deskland.launch_app(&args[1])?;
            println!("app {} launched in window {}", args[1], id);
        }
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }

    Ok(())
}
