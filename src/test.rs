#[cfg(test)]
mod tests {
    use crate::Stack;

    // Tester at en ny stack starter tom
    #[test]
    fn new_stack_is_empty() {
        // Opretter en ny stack med i32
        let s: Stack<i32> = Stack::new();

        // Forventer at stacken er tom
        assert!(s.is_empty());
    }

    // Tester at push og pop virker korrekt (LIFO-princippet)
    #[test]
    fn push_and_pop_i32() {
        // Opretter en tom stack
        let mut s: Stack<i32> = Stack::new();

        // Indsætter to værdier
        s.push(10);
        s.push(20);

        // Forventer at den sidst indsatte værdi
        // kommer ud først (Last In, First Out)
        assert_eq!(s.pop(), Some(20));
        assert_eq!(s.pop(), Some(10));

        // Når stacken er tom, skal pop returnere None
        assert_eq!(s.pop(), None);
    }

    // Tester at pop på en tom stack ikke crasher
    #[test]
    fn pop_on_empty_stack() {
        // Opretter en ny tom stack
        let mut s: Stack<i32> = Stack::new();

        // Der er intet at fjerne, så resultatet skal være None
        assert_eq!(s.pop(), None);
    }

    // Tester at stacken også virker med String (generics)
    #[test]
    fn stack_works_with_strings() {
        // Opretter en stack til String-typer
        let mut s: Stack<String> = Stack::new();

        // Indsætter to strings
        s.push("Hello".to_string());
        s.push("World".to_string());

        // Tester igen LIFO-opførsel
        assert_eq!(s.pop(), Some("World".to_string()));
        assert_eq!(s.pop(), Some("Hello".to_string()));

        // Efter alle elementer er fjernet,
        // skal stacken være tom
        assert!(s.is_empty());
    }
}
