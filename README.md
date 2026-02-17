# ll-rust

An attempt to play with linked lists on Rust

I only worked on ll at school, early 2000s, with C

So no modern C++, no smart pointers, ... and even then it felt
to me not natural working with them.

As doing it with safe Rust seems un-natural I discoverd this excellent
book, but I try to do as much as possible by myself:

https://rust-unofficial.github.io/too-many-lists/

Beware, very clumsy, ugly, ... code ahead ! :)


## Notes

* Can't make it work with methods for now, as &mut self is not of type Self
* ownership bytes in very early
* pattern matching does not move ! That's very cool, I still have to understand why
* with bounds for Debug trait ... we have to include the Debug trait (for derive it's a macro)