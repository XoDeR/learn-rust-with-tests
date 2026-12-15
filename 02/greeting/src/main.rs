fn greet() -> &'static str {
    "Hello, people"
}

fn main() {
    println!("{}", greet());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_hello() {
        let got = greet();
        let want = "Hello, people";

        assert_eq!(got, want);
    }

    // #[test]
    // fn says_hello_to_people() {
    //     let got = ;
    //     let want = ;

    //     assert_eq!(got, want);
    // }
}
