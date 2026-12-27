use core_sys::read_memory_info;

fn main(){
    println!("=== LEZAT OS :: System Check ===");

    match read_memory_info() {
        Ok(mem) => {
            println!(
                "RAM Usage: {:.1} MB / {:.1} MB ({:.1}%)",
                mem.used_mb(),
                mem.total_mb(),
                mem.usage_percentage()
            );
        }
        Err(err) => {
            eprintln!("Error reading memory info: {}", err);
        }
    }
}