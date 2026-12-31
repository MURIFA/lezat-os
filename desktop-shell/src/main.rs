use std::time::Duration;

use ascii_render::Canvas;
use core_sys::{read_cpu_usage, read_memory_info, read_system_info};

fn main() {
    let mut canvas = Canvas::new(62, 11);
    canvas.draw_box(0, 0, 62, 11, " LEZAT OS :: SYSTEM TELEMETRY ");

    match read_system_info() {
        Ok(sys) => {
            canvas.draw_text(2, 2, &format!("Host   : {}", sys.hostname));
            canvas.draw_text(2, 3, &format!("Kernel : {}", sys.kernel));
            canvas.draw_text(2, 4, &format!("Uptime : {}", sys.uptime_formatted()));
        }
        Err(err) => {
            canvas.draw_text(2, 2, &format!("System Error: {}", err));
        }
    }

    match read_memory_info() {
        Ok(mem) => {
            let percent = mem.usage_percentage();
            canvas.draw_text(2, 6, "RAM    :");
            canvas.draw_bar(11, 6, 20, percent);
            canvas.draw_text(
                32,
                6,
                &format!(
                    "{:.0}/{:.0} MB ({:.1}%)",
                    mem.used_mb(),
                    mem.total_mb(),
                    percent
                ),
            );
        }
        Err(err) => {
            canvas.draw_text(2, 6, &format!("RAM Error: {}", err));
        }
    }

    match read_cpu_usage(Duration::from_millis(250)) {
        Ok(cpu) => {
            canvas.draw_text(2, 7, "CPU    :");
            canvas.draw_bar(11, 7, 20, cpu);
            canvas.draw_text(32, 7, &format!("{:.1}%", cpu));
        }
        Err(err) => {
            canvas.draw_text(2, 7, &format!("CPU Error: {}", err));
        }
    }

    canvas.draw_text(2, 9, "Status : Core telemetry online.");

    println!("{}", canvas.render());
}