fn main() {
    // print the range for SIGNED(i) datatype
    /* in this signed datatype will provide from -128 to based on bits u have mentioned */
    println!("SIGNED(i): ");
    println!("- i8 (8bit)   : {} to {} -> small offsets, e.g. a temperature change of -5 degrees", i8::MIN,   i8::MAX);
    println!("- i16 (16bit) : {} to {} -> altitude in metres below/above sea level (Dead Sea ~ -430)", i16::MIN, i16::MAX);
    println!("- i32 (32bit) : {} to {} -> bank account balance or score that can go negative (-1500 debt)", i32::MIN, i32::MAX);
    println!("- i128 (128bit): {} to {} -> very large values, e.g. cryptography or astronomy distances in mm", i128::MIN, i128::MAX);
    println!("\n");

    // ---- Architecture-dependent: isize ----
    println!("--- ISIZE ---");
    println!("- isize ({} bit): {} to {} -> pointer arithmetic and the difference between two positions in memory", isize::BITS, isize::MIN, isize::MAX);
    println!("  or a list, when the result can be negative (e.g. moving a cursor left by 3)");
    println!("\n");

    // print the range for UN-SIGNED(u) datatype
    /* in this UN-SIGNED datatype will provide from 0 to based on bits u have mentioned */
    println!("UN-SIGNED(u): ");
    println!("- u8 (8bit)   : {} to {} -> pixel colour value (red, green, blue 0-255), or a person's age", u8::MIN, u8::MAX);
    println!("- u16 (16bit) : {} to {} -> a port number on a network (0-65535)", u16::MIN, u16::MAX);
    println!("- u32 (32bit) : {} to {} -> an IPv4 address stored as a single number, or a large count of items", u32::MIN, u32::MAX);
    println!("- u128 (128bit): {} to {} -> unique IDs such as UUIDs (128-bit)", u128::MIN, u128::MAX);
    println!("\n");

    // ---- Architecture-dependent: usize ----
    println!("--- USIZE ---");
    println!(" - usize ({} bit): {} to {} -> the length of a list, string or array, and indexes into them", usize::BITS, usize::MIN, usize::MAX);
    println!("   e.g. `let count = names.len();` and `names[0]`");
    println!("\n");
}
