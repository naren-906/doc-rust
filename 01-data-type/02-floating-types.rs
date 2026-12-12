fn main() {
    // print the range for FLOATING-POINT (f) datatype
    /* f32 uses 32 bits and keeps about 7 significant digits.
       f64 uses 64 bits and keeps about 15-16 significant digits. Rust uses f64 by default. */
    println!("FLOATING-POINT(f): ");
    // {:e} prints big and small numbers in scientific notation (e.g. 3.4e38 means 3.4 x 10^38)
    println!("- f32 (32bit): {:e} to {:e} -> smallest step between two values: {:e}", f32::MIN, f32::MAX, f32::EPSILON);
    println!("- f64 (64bit): {:e} to {:e} -> smallest step between two values: {:e}", f64::MIN, f64::MAX, f64::EPSILON);
    println!("\n");

    println!("  --- REAL-TIME USE (FLOATING-POINT) ---");
    println!("- f32 -> shop price or game graphics (positions, colours), where speed matters more than exactness");
    println!("- f64 -> salary, bank balance, GPS coordinates or scientific values (Rust's default type)");
    println!("\n");

    // ---- Example values from the notes ----
    println!("  --- EXAMPLE VALUES ---");
    let price: f32 = 99.5;
    let salary: f64 = 45000.75;
    println!("- price (f32): {}", price);
    println!("- salary (f64): {}", salary);

    // No type written: Rust picks f64 automatically
    let temperature = 36.6;
    println!("- temperature (f64 by default): {}", temperature);
    println!("\n");

    // ---- Pros and cons ----
    // f32 pros: uses 4 bytes, so it's smaller and faster for large arrays of numbers
    // f32 cons: only about 7 digits, so large or precise values get rounded
    // f64 pros: about 15-16 digits, and it's the default
    // f64 cons: uses 8 bytes, so it needs a little more memory
    println!("  --- PROS AND CONS ---");
    println!("- f32 pros: 4 bytes, smaller and faster for big lists of numbers");
    println!("- f32 cons: about 7 digits, so large or precise values get rounded");
    println!("- f64 pros: about 15-16 digits, and it is the default");
    println!("- f64 cons: 8 bytes, a little more memory");
    println!("\n");

    // ---- Decimals are approximate, not exact ----
    // 0.1 + 0.2 cannot be stored exactly in binary, so the result is slightly off.
    // That is why you should not compare decimals with == (use a small tolerance instead).
    println!("  --- PRECISION WARNING ---");
    let sum: f64 = 0.1 + 0.2;
    println!("- 0.1 + 0.2 = {}", sum);
    println!("- sum == 0.3 ? {}", sum == 0.3);
    println!("- close enough to 0.3 ? {}", (sum - 0.3).abs() < f64::EPSILON * 10.0);
    println!("\n");
}
