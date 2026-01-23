use std::{
    cmp::Ordering,
    io::{self, Write},
    str::FromStr,
};

fn read_from_stdin<T>() -> Result<T, T::Err>
where
    T: FromStr,
{
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("read failed");

    s.trim().parse::<T>()
}

fn read_from_stdin_with_retry<T>(prompt: &str) -> T
where
    T: FromStr,
    T::Err: std::fmt::Debug,
{
    loop {
        println!("{}", prompt);
        io::stdout().flush().expect("flush failed");

        match read_from_stdin::<T>() {
            Ok(v) => return v,
            Err(e) => println!("Parse error: {:?}. Try again.", e),
        }
    }
}

fn main() {
    let secret_number = 67;
    loop {
        let guess= read_from_stdin_with_retry::<u8>("what is your guess?");

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
