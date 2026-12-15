const ENGLISH_HELLO_PREFIX: &str = "Hello, ";

fn greet(name: &str) -> String {
    format!("{ENGLISH_HELLO_PREFIX}{name}")
}

fn main() {
    println!("{}", greet("world"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_hello_to_people() {
        let got = greet("Chris");
        let want = "Hello, Chris";

        assert_eq!(got, want);
    }
}
