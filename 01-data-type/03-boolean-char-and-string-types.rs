fn main() {
    // =====================================================================
    // PART 1: BOOLEAN (bool)
    // =====================================================================

    // Stores either true or false.
    println!("BOOLEAN (bool): ");
    let is_logged_in: bool = true;
    println!("- is_logged_in: {}", is_logged_in);
    println!("- is 5 greater than 3? {}", 5 > 3);
    println!("- is 2 equal to 7? {}", 2 == 7);
    println!("\n");

    println!("  --- REAL-TIME USE (BOOLEAN) ---");
    println!("- is_logged_in -> checking whether a user is logged in before showing a page");
    println!("- is_adult     -> checking age >= 18 before allowing a purchase");
    println!("- has_stock    -> checking whether a product is still available");
    println!("\n");

    println!("  --- PROS AND CONS (BOOLEAN) ---");
    println!("- pros: very small (1 byte), perfect for yes/no decisions");
    println!("- cons: only true or false, so use an enum for more states");
    println!("\n");

    // =====================================================================
    // PART 2: CHARACTER (char)
    // =====================================================================

    // Stores a single Unicode character.
    // Important: Rust uses SINGLE quotes for char ('N') and DOUBLE quotes for text ("Naren").
    println!("CHARACTER (char): ");
    let letter: char = 'N';
    let tamil: char = 'அ';
    let emoji: char = '😊';
    println!("- letter: {}", letter);
    println!("- tamil : {}", tamil);
    println!("- emoji : {}", emoji);
    println!("- size of a char: {} bytes", std::mem::size_of::<char>());
    println!("\n");

    println!("  --- REAL-TIME USE (CHARACTER) ---");
    println!("- letter -> a grade such as 'A', or a single key typed by the user");
    println!("- tamil  -> Unicode lets Rust store any language's letters, not only English");
    println!("- emoji  -> chat apps and social media text");
    println!("\n");

    println!("  --- PROS AND CONS (CHARACTER) ---");
    println!("- pros: any Unicode character, including other languages and emoji");
    println!("- cons: 4 bytes each, so long texts are better stored as a String");
    println!("\n");

    // =====================================================================
    // PART 3: STRING (&str and String)
    // =====================================================================

    // ---- &str (string slice) ----
    // A fixed piece of text, stored in the program. You cannot change it.
    println!("&str (string slice): ");
    let greeting: &str = "Hello";
    println!("- greeting: {}", greeting);
    println!("- length  : {} bytes", greeting.len());
    println!("\n");

    // ---- String ----
    // A growable piece of text, stored on the heap. You can change it.
    println!("STRING (String): ");
    let mut name: String = String::from("Naren");
    println!("- name: {}", name);

    name.push_str(" Thiran");        // add text to the end
    name.push('!');                  // add a single char
    println!("- after push_str and push: {}", name);
    println!("\n");

    // Converting between the two
    let from_literal: String = "Rust".to_string();   // &str -> String
    let as_slice: &str = &from_literal;              // String -> &str (borrowing)
    println!("- from_literal: {}, as_slice: {}", from_literal, as_slice);
    println!("\n");

    // Joining text
    let first = String::from("Hello");
    let second = String::from("World");
    let joined = format!("{} {}", first, second);    // format! keeps both strings
    println!("- format!: {}", joined);
    // first + &second moves `first`, so `first` cannot be used afterwards
    let combined = first + " " + &second;
    println!("- with +  : {}", combined);
    println!("\n");

    // Getting part of a string (slicing by byte position; ASCII text is safe)
    let word = "Programming";
    println!("- first 3 letters: {}", &word[0..3]);
    println!("- last 3 letters : {}", &word[word.len() - 3..]);
    println!("\n");

    // Looping over characters vs bytes
    let text = "Rust";
    print!("- characters: ");
    for c in text.chars() {
        print!("{} ", c);
    }
    println!();
    println!("- number of chars: {}", text.chars().count());
    println!("\n");

    // Checking and changing text
    let sentence = "  Learn Rust  ";
    println!("- trimmed     : '{}'", sentence.trim());
    println!("- uppercase   : {}", sentence.to_uppercase());
    println!("- contains Rust? {}", sentence.contains("Rust"));
    println!("\n");

    println!("  --- REAL-TIME USE (STRING / &str) ---");
    println!("- &str   -> fixed labels in code, e.g. \"Submit\" on a button");
    println!("- String -> text the user types, e.g. their name from a form");
    println!("- String -> building a message such as format!(\"Hi {{}}\", name)");
    println!("- &str   -> passing text to a function without copying it");
    println!("\n");

    println!("  --- PROS AND CONS (STRING) ---");
    println!("- &str pros: cheap and fast, no copy needed");
    println!("- &str cons: fixed; cannot be changed or grown");
    println!("- String pros: growable and owned; you can change it freely");
    println!("- String cons: allocates memory, so it costs a little more");
    println!("- tip : use &str for read-only text and String when you need to change it");
    println!("\n");
}
