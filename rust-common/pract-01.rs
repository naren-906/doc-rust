fn add(number_01: f32, number_02: f32) -> f32 {
    return number_01 + number_02
}


fn main(){
    let final_answer = add(20.01, 20.12);
    println!("sum of two value: {} ", final_answer);

    let mut number_of_array = [1,2];
    number_of_array = [2, 3];
    println!("{:?}", number_of_array);

    const EXPECTED_VALUE: f32 = 40.3;
    if final_answer >= EXPECTED_VALUE {
        println!("the value is more than expected value {}", EXPECTED_VALUE);
    }else{
        println!("the value is lesser than expected value {}", EXPECTED_VALUE);
    }
}


