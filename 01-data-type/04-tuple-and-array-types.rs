fn main() {
    // =====================================================================
    // PART 1: TUPLE
    // =====================================================================

    // ---- Tuple (tuple) ----
    // Groups a fixed number of values, and each value can have a different type.
    println!("TUPLE (tuple): ");
    let student: (&str, u8, f64) = ("Naren", 21, 8.5);
    println!("- whole tuple: {:?}", student);
    println!("- name  (index 0): {}", student.0);
    println!("- age   (index 1): {}", student.1);
    println!("- grade (index 2): {}", student.2);
    println!("\n");

    // Destructuring: unpack all values into separate variables in one line
    let (name, age, grade) = student;
    println!("- destructured: {} is {} years old and scored {}", name, age, grade);
    println!("\n");

    // A function can return several values as a tuple
    fn min_max(a: i32, b: i32) -> (i32, i32) {
        if a < b { (a, b) } else { (b, a) }
    }
    let (lo, hi) = min_max(30, 12);
    println!("- min_max(30, 12) -> lo: {}, hi: {}", lo, hi);
    println!("\n");

    // The empty tuple () is called "unit". A function with no return value returns ().
    let nothing: () = ();
    println!("- unit value: {:?}", nothing);
    println!("\n");

    println!("  --- REAL-TIME USE (TUPLE) ---");
    println!("- (x, y)            -> a point on a screen or a map, e.g. (120, 45)");
    println!("- (r, g, b)         -> a colour, e.g. (255, 0, 0) is red");
    println!("- (name, age, city) -> one row of data, such as a customer record");
    println!("- (value, error)    -> a function returning a result and a status together");
    println!("\n");

    println!("  --- PROS AND CONS (TUPLE) ---");
    println!("- pros: groups related values quickly, and each value can have its own type");
    println!("- cons: you access values by position (.0, .1), so names are not clear");
    println!("- cons: the size is fixed; you cannot add or remove items");
    println!("- tip : for named fields, use a struct instead");
    println!("\n");

    // =====================================================================
    // PART 2: ARRAY
    // =====================================================================

    // ---- Array ([T; N]) ----
    // Stores a fixed number of values, and every value must have the SAME type.
    // The type is written as [type; length], e.g. [i32; 3] means 3 integers.
    println!("ARRAY ([T; N]): ");
    let scores: [u8; 5] = [78, 85, 92, 66, 90];
    println!("- whole array: {:?}", scores);
    println!("- first score (index 0): {}", scores[0]);
    println!("- last score  (index 4): {}", scores[4]);
    println!("- how many items (len): {}", scores.len());
    println!("\n");

    // Same value repeated: [value; count]
    let zeros: [i32; 4] = [0; 4];
    println!("- [0; 4] -> {:?}", zeros);
    println!("\n");

    // Looping over an array
    println!("- looping over the scores:");
    for score in scores {
        print!("{} ", score);
    }
    println!("\n");

    // Changing a value needs mut
    let mut temperatures = [20, 22, 19];
    temperatures[1] = 25;
    println!("- after changing index 1: {:?}", temperatures);
    println!("\n");

    // Two-dimensional array: an array of arrays (like a grid or table)
    let grid: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    println!("- grid row 0: {:?}", grid[0]);
    println!("- grid row 1, column 2: {}", grid[1][2]);
    println!("\n");

    // Out-of-bounds access panics at runtime, so it is checked by Rust:
    // let bad = scores[10];   // panic: index out of bounds
    // Using .get() returns an Option instead of crashing:
    match scores.get(10) {
        Some(value) => println!("- index 10 value: {}", value),
        None => println!("- index 10 does not exist (safe check with .get())"),
    }
    println!("\n");

    println!("  --- REAL-TIME USE (ARRAY) ---");
    println!("- [u8; 5]       -> five exam scores for one student");
    println!("- [i32; 7]      -> temperature readings for each day of the week");
    println!("- [[i32; 3]; 3] -> a tic-tac-toe board or a small game map");
    println!("- [u8; 3]       -> RGB colour as three values, e.g. [255, 0, 0] is red");
    println!("\n");

    println!("  --- PROS AND CONS (ARRAY) ---");
    println!("- pros: very fast, stored in one continuous block of memory");
    println!("- pros: size is known at compile time, so there is no extra overhead");
    println!("- cons: the size is fixed; you cannot add or remove items");
    println!("- cons: every item must have the same type");
    println!("- tip : for a list that can grow, use Vec<T>");
    println!("\n");
}
