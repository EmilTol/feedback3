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

    // Tester at peek på en tom stack giver None
    #[test]
    fn peek_on_empty_stack() {
        // Opretter en ny tom stack
        let s: Stack<i32> = Stack::new();

        // Der er intet at kigge på
        assert_eq!(s.peek(), None);
    }

    // Tester LIFO med 1, 2, 3
    #[test]
    fn lifo_push_1_2_3() {
        // Opretter en tom stack
        let mut s: Stack<i32> = Stack::new();

        // Indsætter 1, 2, 3
        s.push(1);
        s.push(2);
        s.push(3);

        // Sidste ind, første ud
        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.pop(), Some(1));
    }

    // Tester at peek ikke fjerner elementet
    #[test]
    fn peek_does_not_remove_element() {
        // Opretter en tom stack
        let mut s: Stack<i32> = Stack::new();
        s.push(42);

        // Længden må ikke ændre sig efter peek
        let len_before = s.data.len();
        assert_eq!(s.peek(), Some(&42));
        assert_eq!(s.data.len(), len_before);

        // Elementet skal stadig kunne poppes bagefter
        assert_eq!(s.pop(), Some(42));
    }

    // Tester at is_empty bliver false efter push
    #[test]
    fn is_empty_false_after_push() {
        // Opretter en ny stack
        let mut s: Stack<i32> = Stack::new();
        assert!(s.is_empty());

        // Efter push er den ikke tom længere
        s.push(99);
        assert!(!s.is_empty());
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
