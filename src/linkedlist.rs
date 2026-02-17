// for the Debug trait in bounds
// use std::fmt::Debug;

#[derive(Debug)]
struct LinkedList<T> {
    elem: T,
    next: Option<Box<LinkedList<T>>>
}

// can't find a way to make a method as 
// I struggle with the fact that &mut self is not of type Self
fn push<T>(ll: LinkedList<T>, elem: T) -> LinkedList<T> {
    LinkedList {
        elem,
        next: Some(Box::new(ll))
    }
}

fn pop<T>(ll: LinkedList<T>) -> (Option<T>, Option<LinkedList<T>>) {
    match ll.next {
        None => (Some(ll.elem), None),
        Some(_) => {
            (Some (ll.elem), Some(*(ll.next.unwrap())))
        }
    }
}


#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_create() {
        let a = LinkedList {
            elem: 1,
            next: Some(
                Box::new(
                    LinkedList {
                        elem: 2,
                        next: None
                    }
                )
            )
        };

        println!("{:?}", a);
    }

    #[test]
    fn test_push() {
        let a = LinkedList {
            elem: 1,
            next: Some(
                Box::new(
                    LinkedList {
                        elem: 3,
                        next: None
                    }
                )
            )
        };

        let b = push(a, 3);

        assert!(b.next.unwrap().next.unwrap().elem == 3);
    }

    #[test]
    fn test_pop() {
        let a = LinkedList {
            elem: 1,
            next: Some(
                Box::new(
                    LinkedList {
                        elem: 2,
                        next: None
                    }
                )
            )
        };

        let (elem, ll) = pop(a);

        assert!(elem.unwrap() == 1);
        // println!("{:?}", ll);
        assert!(ll.unwrap().elem == 2);
    }
}