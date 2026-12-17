# RUST.Notes

## Variables

-> Assigned with 'let' keyword
-> Print to standatrd output by print!() or ptintln!()
-> Scope of a variable defined by the block of code in which it is declared
-> Function is a named block of code that is reusable
-> Ahadowing allows a variable to be re-declared in the same scope with the same name

## Number - Integer Types

-> Signed Integer : Can represent both +ve and -ve Integer
-> Unsigned Integer : Always +ve Integer

[length , Signed , Unsigned] -> [8,i8,u8], [16,i16,u16], [32,i32,u32], [64,i64,u64], [128,i128,u128], [arch,isize,usize]

|Length|Signed|Unsigned|
|---|---|---|
|8|i8|u8|
|16|i16|u16|
|32|i32|u32|
|64|i64|u64|
|128|i128|u128|
|arch|isize|usize|

Default types [Integer] -> i32
Default types [Float] -> f64

## Numbers - usize & isize

-> Architeacture dependent
-> On 32-bit Architeacture = usize & isize = 32-bit
-> On 64-bit Architeacture = usize & isize = 64-bit
> Pointer sized Integer typew , matches size of a word in given platform

# Word 
-> Processer doesn't read 1byte at a time for memory , reads 1 word at a time
-> In a 32bit platform word size = 4bytes
-> In a 64bit platform word size = 8bytes

-> usize gives you the guarantee to be always big enough to any pointer or any offset in a data structure

## Numbers - Float Point
-> f32 - size of 32bits
-> f64 - size of 64bits
-> default type = f64
-> Representation according to IEEE-754 specification