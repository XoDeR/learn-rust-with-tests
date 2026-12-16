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

        assert_correct_message(&got, "Hello, Chris");
    }

    #[test]
    fn says_hello_people_when_param_is_empty_string() {
        let got = greet("");

        assert_correct_message(&got, "Hello, people")
    }

    /// aux test function
    fn assert_correct_message(got: &str, want: &str) {
        assert_eq!(got, want);
    }
}
