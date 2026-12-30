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

| Length | Signed | Unsigned |
| ------ | ------ | -------- |
| 8      | i8     | u8       |
| 16     | i16    | u16      |
| 32     | i32    | u32      |
| 64     | i64    | u64      |
| 128    | i128   | u128     |
| arch   | isize  | usize    |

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

## Boolean Logic & Logical Operators

-> Boolean logic works on `bool` values: `true` (`1`) or `false` (`0`)
-> Logical operators support **short-circuit evaluation** (`&&` stops if left is `false`; `||` stops if left is `true`)

### Logical Operator Symbols

| Operator | Symbol | Meaning | Example | Result |
| -------- | ------ | ------- | ------- | ------ |
| Logical AND | `&&` | `true` only if both sides are `true` | `true && false` | `false` |
| Logical OR | `\|\|` | `true` if at least one side is `true` | `true \|\| false` | `true` |
| Logical NOT | `!` | Inverts `true` ↔ `false` | `!true` | `false` |

### Logic Gate Diagrams

```text
AND (A && B)               OR (A || B)                NOT (!A)
A ──\                      A ──\                      
     | AND )── A && B           ) OR )── A || B       A ──|>o── !A
B ──/                      B ──/                      
```

### Logical Truth Tables

#### AND (`&&`)

| A | B | A `&&` B |
| ----- | ----- | -------- |
| `false` | `false` | `false` |
| `false` | `true` | `false` |
| `true` | `false` | `false` |
| `true` | `true` | `true` |

#### OR (`||`)

| A | B | A `\|\|` B |
| ----- | ----- | -------- |
| `false` | `false` | `false` |
| `false` | `true` | `true` |
| `true` | `false` | `true` |
| `true` | `true` | `true` |

#### NOT (`!`)

| A | `!`A |
| ----- | ---- |
| `false` | `true` |
| `true` | `false` |

---

## Bitwise Operators

-> Bitwise operations manipulate individual bits (`0` and `1`) of integer values
-> Note: Rust uses `!` for Bitwise NOT (not `~`)

### Bitwise Operator Symbols

| Operator | Symbol | Meaning | Example (`u8`) | Result |
| -------- | ------ | ------- | -------------- | ------ |
| Bitwise AND | `&` | `1` if both bits are `1` | `0b0101 & 0b0011` | `0b0001` (`1`) |
| Bitwise OR | `\|` | `1` if either bit is `1` | `0b0101 \| 0b0011` | `0b0111` (`7`) |
| Bitwise XOR | `^` | `1` if bits are different | `0b0101 ^ 0b0011` | `0b0110` (`6`) |
| Bitwise NOT | `!` | Flips every bit (`0` ↔ `1`) | `!0b0000_0101_u8` | `0b1111_1010` (`250`) |
| Left Shift | `<<` | Shifts bits left, fills right with `0` (× 2^n) | `0b0001 << 3` | `0b1000` (`8`) |
| Right Shift | `>>` | Shifts bits right (÷ 2^n) | `0b1000 >> 2` | `0b0010` (`2`) |

### Bitwise Truth Table

| Bit A | Bit B | `A & B` (AND) | `A \| B` (OR) | `A ^ B` (XOR) | `!A` (NOT A) |
| :---: | :---: | :-----------: | :-----------: | :-----------: | :----------: |
| `0` | `0` | `0` | `0` | `0` | `1` |
| `0` | `1` | `0` | `1` | `1` | `1` |
| `1` | `0` | `0` | `1` | `1` | `0` |
| `1` | `1` | `1` | `1` | `0` | `0` |

### Bitwise Operation Diagrams

#### Bit-by-Bit Alignment (`A = 5`, `B = 3`)

```text
  A = 5  ->  0 1 0 1        A = 5  ->  0 1 0 1        A = 5  ->  0 1 0 1
  B = 3  ->  0 0 1 1        B = 3  ->  0 0 1 1        B = 3  ->  0 0 1 1
  ------------------        ------------------        ------------------
  A & B  ->  0 0 0 1 (1)    A | B  ->  0 1 1 1 (7)    A ^ B  ->  0 1 1 0 (6)
```

#### Bitwise Shifting (`<<` and `>>`)

```text
Left Shift (1 << 3 = 8):
  Before: [0][0][0][0][0][0][0][1]   (1)
            <<  <<  <<  (shift left by 3, fill right with 0)
  After:  [0][0][0][0][1][0][0][0]   (8)

Right Shift (8 >> 2 = 2):
  Before: [0][0][0][0][1][0][0][0]   (8)
                    >>  >>  (shift right by 2)
  After:  [0][0][0][0][0][0][1][0]   (2)
```

-> **Unsigned (`u*`) right shift:** Logical shift — fills left with `0`
-> **Signed (`i*`) right shift:** Arithmetic shift — fills left with the sign bit (`0` for `+`, `1` for `-`)

---

## All Other Rust Operators

### 1. Arithmetic & Unary Operators

-> Note: Rust does **not** have `++` or `--` increment/decrement operators (use `x += 1` / `x -= 1` instead)

#### Symbols

| Operator | Symbol | Meaning | Example | Result |
| -------- | ------ | ------- | ------- | ------ |
| Addition | `+` | Adds two numbers | `1 + 2` | `3` |
| Subtraction | `-` | Subtracts right from left | `5 - 2` | `3` |
| Unary Negation | `-` | Negates a signed number or float | `-5` | `-5` |
| Multiplication | `*` | Multiplies two numbers | `3 * 50` | `150` |
| Division | `/` | Divides left by right (truncates for integers) | `7 / 2` | `3` |
| Remainder | `%` | Remainder after division | `7 % 2` | `1` |

#### Diagram (Integer `/` and `%` Breakdown)

```text
   7 / 2 = 3   (quotient: how many full 2s fit in 7)
   7 % 2 = 1   (remainder: what is left over)

   [2] + [2] + [2] + [1] = 7
    └───── 3 ─────┘   └── remainder (1)
```

#### Outcome Table (Sign & Type Behavior)

| Expression | `a` Sign | `b` Sign | Quotient (`a / b`) | Remainder (`a % b`) |
| ---------- | -------- | -------- | ------------------ | ------------------- |
| `7 / 2`, `7 % 2` | `+` | `+` | `+3` | `+1` |
| `-7 / 2`, `-7 % 2` | `-` | `+` | `-3` | `-1` |
| `7 / -2`, `7 % -2` | `+` | `-` | `-3` | `+1` |
| `-7 / -2`, `-7 % -2` | `-` | `-` | `+3` | `-1` |

---

### 2. Comparison (Relational) Operators

-> Always evaluate two values and produce a `bool` (`true` or `false`)

#### Symbols

| Operator | Symbol | Meaning | Example | Result |
| -------- | ------ | ------- | ------- | ------ |
| Equal | `==` | Equal to | `5 == 5` | `true` |
| Not Equal | `!=` | Not equal to | `5 != 3` | `true` |
| Greater Than | `>` | Strictly greater | `5 > 3` | `true` |
| Less Than | `<` | Strictly less | `3 < 5` | `true` |
| Greater or Equal | `>=` | Greater than or equal | `5 >= 5` | `true` |
| Less or Equal | `<=` | Less than or equal | `3 <= 5` | `true` |

#### Diagram

```text
   Left (a) ──┐
              ├──[ ==, !=, <, >, <=, >= ]──▶ bool (true / false)
   Right (b) ─┘
```

#### Comparison Truth Table

| Case | Example (`a, b`) | `a == b` | `a != b` | `a < b` | `a <= b` | `a > b` | `a >= b` |
| ---- | ---------------- | :------: | :------: | :-----: | :------: | :-----: | :------: |
| `a < b` | `3, 5` | `false` | `true` | `true` | `true` | `false` | `false` |
| `a == b` | `5, 5` | `true` | `false` | `false` | `true` | `false` | `true` |
| `a > b` | `7, 5` | `false` | `true` | `false` | `false` | `true` | `true` |

---

### 3. Assignment & Compound Assignment Operators

-> In Rust, assignments return `()` (unit), so chaining `a = b = 1` is not allowed
-> Compound assignments require the target variable to be `mut`

#### Symbols

| Operator | Symbol | Meaning / Equivalent | Example |
| -------- | ------ | -------------------- | ------- |
| Assignment | `=` | Binds, copies, or moves value | `let x = 5;` |
| Arithmetic Assign | `+=`, `-=`, `*=`, `/=`, `%=` | `x = x <op> y` | `x += 2;` |
| Bitwise / Shift Assign | `&=`, `\|=`, `^=`, `<<=`, `>>=` | `x = x <op> y` | `x <<= 1;` |

#### Diagram

```text
   let mut x = 4;      x += 3; (reads x=4, computes 4+3, writes x=7)
   ┌─────┐             ┌─────┐     +3     ┌─────┐
   │  4  │  ─────────▶ │  4  │ ─────────▶ │  7  │
   └─────┘             └─────┘            └─────┘
```

#### State-Transition Table (Starting with `let mut x = 6;`)

| Statement | Expanded Form | Value Before | Value After |
| --------- | ------------- | :----------: | :---------: |
| `x += 2` | `x = x + 2` | `6` | `8` |
| `x -= 2` | `x = x - 2` | `6` | `4` |
| `x *= 2` | `x = x * 2` | `6` | `12` |
| `x /= 2` | `x = x / 2` | `6` | `3` |
| `x %= 4` | `x = x % 4` | `6` | `2` |
| `x &= 3` | `x = x & 3` (`0110 & 0011`) | `6` | `2` |
| `x \|= 1` | `x = x \| 1` (`0110 \| 0001`) | `6` | `7` |
| `x ^= 3` | `x = x ^ 3` (`0110 ^ 0011`) | `6` | `5` |
| `x <<= 1` | `x = x << 1` | `6` | `12` |
| `x >>= 1` | `x = x >> 1` | `6` | `3` |

---

### 4. Range Operators

#### Symbols & Outcome Table

| Syntax | Type | Meaning | Values for `[0, 1, 2, 3, 4]` | Start Included? | End Included? |
| ------ | ---- | ------- | ---------------------------- | :-------------: | :-----------: |
| `a..b` | `Range` | Half-open (`a` to `b - 1`) | `1..4` → `1, 2, 3` | Yes | No |
| `a..=b` | `RangeInclusive` | Closed (`a` through `b`) | `1..=4` → `1, 2, 3, 4` | Yes | Yes |
| `a..` | `RangeFrom` | From `a` to end | `2..` → `2, 3, 4` | Yes | Open |
| `..b` | `RangeTo` | From start to `b - 1` | `..3` → `0, 1, 2` | Open | No |
| `..=b` | `RangeToInclusive` | From start through `b` | `..=3` → `0, 1, 2, 3` | Open | Yes |
| `..` | `RangeFull` | Full range | `..` → `0, 1, 2, 3, 4` | Open | Open |

#### Diagram

```text
Index:  [0]──[1]──[2]──[3]──[4]
1..4  :      [1]──[2]──[3)        (4 excluded)
1..=4 :      [1]──[2]──[3]──[4]   (4 included)
2..   :           [2]──[3]──[4]──>
..3   : [0]──[1]──[2)             (3 excluded)
```

---

### 5. Borrowing, Reference & Dereference Operators

#### Symbols

| Operator | Symbol | Meaning | Example |
| -------- | ------ | ------- | ------- |
| Shared Borrow | `&` | Creates an immutable reference (`&T`) | `let r = &x;` |
| Mutable Borrow | `&mut` | Creates an exclusive mutable reference (`&mut T`) | `let r = &mut x;` |
| Dereference | `*` | Accesses the value behind a reference/pointer | `*r += 1;` |

#### Diagram

```text
Stack:
  r  [ pointer ] ──────▶  x  [ 10 ]
       (&x / &mut x)         (*r reads/modifies 10)
```

#### Borrow Rules Table

| Borrow Type | Syntax | Multiple Allowed at Once? | Can Modify Value? |
| ----------- | ------ | :-----------------------: | :---------------: |
| Shared (Immutable) | `&x` | Yes | No |
| Exclusive (Mutable) | `&mut x` | No (only 1 active) | Yes |

---

### 6. Type Cast Operator (`as`)

#### Symbol

| Operator | Symbol | Meaning | Example |
| -------- | ------ | ------- | ------- |
| Primitive Cast | `as` | Explicit numeric/pointer/enum conversion (no implicit numeric widening in Rust) | `38_u8 as u16`, `9.6 as f32` |

#### Diagram

```text
  Widening (safe):      38_u8  [ 00100110 ] ──(as u16)──▶ [ 00000000 00100110 ]  (38)
  Narrowing (truncates): 257_u16 [ 00000001 00000001 ] ──(as u8)──▶ [ 00000001 ] (1)
```

#### Cast Outcome Table

| Expression | Source → Target | Behavior | Result |
| ---------- | --------------- | -------- | ------ |
| `38_u8 as u16` | Smaller → Larger | Zero-extends (unsigned) / Sign-extends (signed) | `38` |
| `257_u16 as u8` | Larger → Smaller | Truncates upper bits | `1` |
| `9.9_f64 as i32` | Float → Int | Truncates toward zero | `9` |
| `true as u8` | `bool` → Int | `false` → `0`, `true` → `1` | `1` |

---

### 7. Error Propagation Operator (`?`)

#### Symbol

| Operator | Symbol | Meaning | Example |
| -------- | ------ | ------- | ------- |
| Try / Propagate | `?` | Unwraps `Ok(v)` / `Some(v)`, or returns `Err(e)` / `None` early from the function | `let n = text.parse::<i32>()?;` |

#### Diagram

```text
expr? ──┬── Ok(val) / Some(val) ──▶ unwraps to `val` and continues
        └── Err(e)  / None      ──▶ returns Err(e) / None from current fn
```

#### Truth / Outcome Table

| Input Value | Result of `expr?` | Function Continues? |
| ----------- | ----------------- | :-----------------: |
| `Ok(42)` | Evaluates to `42` | Yes |
| `Err(e)` | Returns `Err(e)` early | No |
| `Some(42)` | Evaluates to `42` | Yes |
| `None` | Returns `None` early | No |

---

### 8. Path, Access, Call, Macro & Closure Symbols

#### Symbols

| Operator / Symbol | Name | Meaning | Example |
| ----------------- | ---- | ------- | ------- |
| `::` | Path Separator | Accesses modules, types, or associated items | `i8::MAX`, `std::any::type_name` |
| `::<T>` | Turbofish | Explicitly specifies generic type parameters | `"42".parse::<i32>()` |
| `.` | Member Access | Accesses struct fields, tuple fields, or methods | `tuple.0`, `s.len()` |
| `[]` | Indexing / Slicing | Accesses element(s) by index or range | `arr[0]`, `&arr[1..3]` |
| `()` | Call / Grouping | Calls a function, groups expressions, or creates a tuple | `add(1, 2)`, `(1, 2)` |
| `!` | Macro Invocation | Expands a macro (not logical/bitwise NOT when after a name) | `println!("Hi")`, `assert_eq!(a, b)` |
| `\|args\| expr` | Closure | Defines an anonymous function | `let add = \|a, b\| a + b;` |

#### Diagram (Syntax Anatomy)

```text
   std::str::FromStr::from_str::<i32>("42")?
   └─┬─┘ └───┬──┘     └───┬──┘ └──┬─┘ └─┬─┘│
   module   type       method  turbofish arg try/unwrap

   vec[1..3].len()
   └┬┘└─┬──┘ └┬─┘
  slice range method call
```

---

### 9. Operator Precedence (Highest to Lowest)

| Priority | Category | Operators |
| :------: | -------- | --------- |
| 1 (Highest) | Paths, Calls, Fields, Index, Try | `::`, `.`, `()`, `[]`, `?` |
| 2 | Unary Operators | `-` (negate), `!` (NOT), `*` (deref), `&`, `&mut` |
| 3 | Type Cast | `as` |
| 4 | Multiplicative | `*`, `/`, `%` |
| 5 | Additive | `+`, `-` |
| 6 | Bitwise Shift | `<<`, `>>` |
| 7 | Bitwise AND | `&` |
| 8 | Bitwise XOR | `^` |
| 9 | Bitwise OR | `\|` |
| 10 | Comparison | `==`, `!=`, `<`, `>`, `<=`, `>=` |
| 11 | Logical AND | `&&` |
| 12 | Logical OR | `\|\|` |
| 13 | Ranges | `..`, `..=` |
| 14 (Lowest) | Assignment & Closures | `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `\|=`, `^=`, `<<=`, `>>=`, `\|..\|` |

# Basic Types Recape
-> Char: Single character of size 4bytes
-> Bool: Boolean value of true or false of size 1byte
-> Unit: Empty tuple of size 0 bytes, used to return "nothing" in expressions or functions
-> Statement:
    - Instructions that perform some action but do not produce a value 
    - Function definations are statements as well as code that ends with ";" (usually)
  - e.g : Evaluate to a resultant value 

## Basic Types - Recap 

# functions:
  -> Block of reusable code that performs a specific tasks
  -> Can take arguments, processes those inputs and returns a result

# Diverging Functions:
  -> Never returns to the celler
  -> e.g. panic, ,looping forever, quitting the program

# Ownership
  -> Rust's Ownership system is unique and sets it apart from other programming languages
  -> Set of rules that govern memory menagement
  -> Rules are enforced at compile time
  -> If any of the rules are violated, the propgram won't compile

# Three Rules of Ownership 
1.Each value in Rust has an owner
2.There can be one owner at a time 
3.When the owner goes out of scope, the value will be dropped
## OWNER : The owner of a value is the variable or data structure that holds it and is responsible for allocating and freezing the memory used to store the data

# Scope 
-> Range with in a program for which an item is valid
## Global scope:
    -> Accessible throughout the entire program
## Local scope:
    -> Accessible only within particular function or block of code 
    -> Not accessible outside of that function or block

<!-- Exmple of Scope -->
{                       // s is not valid here, it's not yet declared
  let s = "hello";      // s is valid from this point forward

  // do stuff with s
}                       // This cope is not not over , and s is no longer valid 

-> When s comes into scope, it is valid.
-> It remains avlid until it goes out of scope.
-> General Rules: Scope ends where block of code ends (curly brackets)

# MEMORY
-> Component in a computer to store data and instructions for the processer to execute
-> Random Access Memory (RAM) is volatile, when power turned off all contects are lost.
-> Two types of regions in the RAM used by a program at runtime: Stack and Heap memory

## Stack Memory:
-> Last In First Out (LIFO)
-> All data stored on the stack must have a known, fixed size(like integers, floats, char, bool, etc.....)
-> Pushing to the stack in faster tham allocating on the heap, because the location for new data is always at the top of the stack
-> Types of unknown size will get allocated to the heap and a pointer to the value is pushed to the stack, because a pointer is fixed size (usize) 

e.g.
fn main () {
  let x = 42;
  let y = 10;
  let z = add_numbers(x,y);

  println!("This result is {}", z);
}

fn add_numbers(a: i32, b:i32) -> i32 {
  let c = a + b ;
  c 
}

STEPS -> (1) add_numbers()    main() 
              a, b, c          x, y, z

## Heap Memory
-> Data of no known, fixed size belongs on the heap
-> Allocating data on the heap will return a pointer (an address to location where data has been allocated)
-> Allocating on the heap is slower than Pushing to stack 
-> Accessing data on the heap is also slower, as it has to be accessed using a pointer which pointer which points to an address

# The String Type
-> All types converted so far were fixed size
-> String is mutable
-> String size can change at runtime 
-> String stored on the stack with a pointer to the heap 
-> Value of String is stored on the heap 

// let s1 = String::from("hello");

Name    | Value    index | Value       # ptr: Pointer to data stored on the heap
ptr     |      |--> 0    |   h         # len: Data size in bytes
len     |   5  |    1    |   e         # capacity: Total amount of memory received from the allocator
capacity|   5  |    2    |   l
                    3    |   l         Size of s1 will be 24bytes 3*8 bytes(usize)
                    4    |   o 

# Copy vs Move 
-> Scalar values with fixed sizes (all types we converted at the beginning) will automatically get copied in the stack, copying here is cheap

-> Dynamically sized data won't get copied, but moved, copying would be too expensive

let x = 5;
let y = x;

Here, the integer value of variable x will get copied into y and both variables are usable , because i32 value has been copied -> i32 is fixed!

let s1 = String::from("hello");
let s2 = s1;

As s1 is just a pointer to data on the heap just the pointer will get copied into s2,NOT the whole data on the heap!

-------------------------------
let s1 = String::from("hello");
let s2 = s1;
-------------------------------

        s1                   s2                  Index  |  Value 
name     | value     name     | value               0   |    h
ptr      |   a       ptr      |   a                 1   |    e
len      |   5       len      |   5                 2   |    l
capacity |   5       capacity |   5                 3   |    l 
                                                    4   |    o 
-> s1 and s2 point to the same location in heap memory 
-> This rule violate the second rule which says that there can only be ONE owner at a time 
-> So, the first variable s1 will be dropped and cann't be used after assigning it to s2, to avoid dangling pointers

# Deep Copy 

let s1 = String::from("hello");
let s2 = s1.clone();

println!("s1 = {}, s2 = {}", s1, s2);

          s1                                                  s2
  name     |  value       index | value              name     |  value            index  |   value 
  ptr      |    a    --->   0   |   h                ptr      |    a                0    |     h  
  len      |    5           1   |   e                len      |    5                1    |     e  
  capacity |    5           2   |   l                capacity |    5                2    |     l 
                            3   |   l                                               3    |     l 
                            4   |   o                                               4    |     o  
# Ownership And functions

-> Passing a value to a function follows the **exact same rules as variable assignment** (`let y = x;`):
  - **Fixed-size (`Copy`) types** (`i32`, `f64`, `bool`, `char`, etc.) are **copied** on the stack → still valid in the caller
  - **Heap-allocated (non-`Copy`) types** (`String`, `Vec<T>`, etc.) are **moved** into the function → no longer valid in the caller unless returned back

---

## 1. Passing Values to Functions (Move vs Copy)

```rust
fn main() {
    let s = String::from("hello"); // s comes into scope (owns heap data)
    takes_ownership(s);            // s's value MOVES into the function
                                   // s is no longer valid here!

    // println!("{}", s);          // ERROR: borrow of moved value: `s`

    let x = 5;                     // x comes into scope (i32 implements Copy)
    makes_copy(x);                 // x is COPIED into the function
    println!("x is still: {}", x); // OK! x is still valid here
} // x goes out of scope. s was already moved, so nothing extra happens for s.

fn takes_ownership(some_string: String) { // some_string comes into scope
    println!("{}", some_string);
} // some_string goes out of scope and `drop` frees the heap memory

fn makes_copy(some_integer: i32) {        // some_integer comes into scope
    println!("{}", some_integer);
} // some_integer goes out of scope (stack value popped; nothing special happens)
```

### Diagram (Move vs Copy in Function Calls)

```text
1. Move (String):
    main()                        takes_ownership()              Heap
    s [INVALID after move]  ───▶  some_string [ptr, len, cap] ──▶ "hello"
                                  (dropped & freed at `}`)

2. Copy (i32):
    main()                        makes_copy()
    x [ 5 ] (still valid!)  ───▶  some_integer [ 5 ] (independent copy on stack)
```

---

## 2. Returning Values & Ownership

-> Returning a value from a function **transfers ownership back** to the caller

```rust
fn main() {
    let s1 = gives_ownership();         // gives_ownership moves its return value into s1

    let s2 = String::from("hello");     // s2 comes into scope
    let s3 = takes_and_gives_back(s2);  // s2 is moved into the function,
                                        // which moves its return value into s3
    // s2 is no longer valid here!
    println!("s1 = {}, s3 = {}", s1, s3);
} // s3 and s1 go out of scope and are dropped. s2 was moved, so nothing happens.

fn gives_ownership() -> String {
    let some_string = String::from("yours"); // some_string comes into scope
    some_string                              // returned & moved out to caller
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string                                 // returned & moved back out to caller
}
```

### Ownership Flow Diagram

```text
gives_ownership()                    main()                    takes_and_gives_back()
some_string ("yours") ───move───▶    s1 (owner of "yours")
                                      s2 (owner of "hello") ───move───▶ a_string ("hello")
                                      s3 (owner of "hello") ◀──move───  a_string ("hello")
```

-> Notice: `s2` is moved **in** and can no longer be used; `s3` receives the ownership **back**.

---

## 3. Returning Multiple Values (Using a Tuple)

-> If a function needs to use a `String` **and** let the caller keep using it without borrowing, you can return ownership along with extra data in a tuple:

```rust
fn main() {
    let s1 = String::from("hello");
    let (s2, len) = calculate_length(s1);

    println!("The length of '{}' is {}.", s2, len);
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len(); // len() returns the length of a String
    (s, length)           // return BOTH ownership of s and its length
}
```

```text
s1 ("hello") ──move──▶ calculate_length(s) ──returns (s, 5)──▶ s2 ("hello"), len (5)
```

-> Doing this for every function is tedious — that's why Rust introduces **References & Borrowing (`&T`)** to let a function use a value *without* taking ownership:

```rust
fn calculate_length(s: &String) -> usize { // borrows s, does NOT own it
    s.len()
}
```

---

## Summary Table: Functions & Ownership

| Pattern | Example Call | Happens to Caller's Variable | Where Memory Is Freed |
| ------- | ------------ | ---------------------------- | --------------------- |
| **Pass `Copy` type** | `makes_copy(x)` (`i32`) | Copied — still usable | Caller's stack frame |
| **Pass `Move` type** | `takes_ownership(s)` (`String`) | Moved — **invalid** in caller | End of callee function (`}`) |
| **Return new value** | `let s1 = gives_ownership();` | Caller becomes the owner | End of caller scope (`}`) |
| **Move in & return** | `let s3 = takes_and_gives_back(s2);` | `s2` invalid; `s3` owns value | End of caller scope (`}`) |
| **Clone before call** | `takes_ownership(s.clone());` | Deep copy moved; `s` still usable | Both freed in their own scopes |
| **Borrow (reference)** | `use_string(&s)` | Borrowed — `s` still owns & stays usable | End of caller scope (`}`) |

# Preventing Issues 
-> Ownership prevents memory safety issues:
    - Danging pointers
    - Double-free 
      - Trying to free memory that has already been freed 
    - Memory leaks
      - Not freeing memory that should have been freed
      
# Borrowing
-> Way of temporarily access data without talking ownership of it 
-> When Borrowing, you're talking a reference (pointer) to the datam not the data itself
-> Preventation of dangling pointers and data races
-> Data can be borrowerd immutabely and mutaly
-> There are certain rules when borrowing which we have to comply with, otherwise the program wouldn't complile
## Rules of References 
1. At any given time, you can have either one mutable reference or any number of immutable references 
2. References must always be valid 

---

## Examples of References (Code & Diagrams)

### 1. Immutable Reference (`&T`) — Read-Only Borrow

-> Passing `&s1` lets `calculate_length` **read** `s1` without taking ownership, so `s1` is still valid afterward.

```rust
fn main() {
    let s1 = String::from("hello"); // s1 owns "hello"
    let len = calculate_length(&s1); // borrow s1 immutably (no move!)

    println!("The length of '{}' is {}.", s1, len); // s1 is still valid!
}

fn calculate_length(s: &String) -> usize { // s is a reference to a String
    s.len()
} // s goes out of scope, but does NOT drop what it refers to (it doesn't own it)
```

#### Memory Diagram

```text
   calculate_length()          main()                          Heap
   ┌───────────────┐           ┌────────────────────┐          ┌───┬───┬───┬───┬───┐
   │ s (ptr)  ─────┼──────────▶│ s1                 │          │ h │ e │ l │ l │ o │
   └───────────────┘           │   ptr  ────────────┼─────────▶└───┴───┴───┴───┴───┘
    (&String, borrows)         │   len: 5           │            0   1   2   3   4
                               │   capacity: 5      │
                               └────────────────────┘
```

---

### 2. Multiple Immutable References (Allowed)

-> You can have **any number** of immutable references (`&T`) at the same time because none of them can modify the data.

```rust
fn main() {
    let s = String::from("hello");

    let r1 = &s; // OK
    let r2 = &s; // OK (multiple readers allowed)
    println!("{} and {}", r1, r2);
}
```

```text
   r1 (&s) ──┐
             ├──▶  s [ptr, len, cap] ──▶ "hello"  (read-only, safe!)
   r2 (&s) ──┘
```

---

### 3. Mutable Reference (`&mut T`) — Read & Modify

-> To modify a borrowed value, **both** the owner (`let mut s`) and the reference (`&mut s`) must be marked `mut`.

```rust
fn main() {
    let mut s = String::from("hello");
    change(&mut s); // exclusive mutable borrow

    println!("{}", s); // prints: hello, world
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
```

#### Memory Diagram

```text
   change()                       main()                          Heap
   ┌───────────────────┐          ┌────────────────────┐          ┌────────────────┐
   │ some_string (ptr) ┼─────────▶│ mut s              │          │ "hello, world" │
   └───────────────────┘          │   ptr  ────────────┼─────────▶│ (mutated!)     │
    (&mut String, ONLY 1 allowed) │   len: 12          │          └────────────────┘
                                  └────────────────────┘
```

---

### 4. Rule 1 in Action: Avoiding Conflicts (and Borrow Scopes)

-> You **cannot** have two `&mut` references active at the same time, and you **cannot** mix `&` and `&mut` while the immutable references are still being used.

```rust
fn main() {
    let mut s = String::from("hello");

    let r1 = &s; // immutable borrow starts
    let r2 = &s; // another immutable borrow (OK)
    println!("{} and {}", r1, r2);
    // r1 and r2 are NOT used after this line -> their borrows END here!

    let r3 = &mut s; // OK! No active immutable borrows remain
    r3.push_str("!");
    println!("{}", r3);
}
```

```rust
// ❌ COMPILE ERROR: two mutable borrows active at once
let mut s = String::from("hello");
let r1 = &mut s;
let r2 = &mut s; // ERROR: cannot borrow `s` as mutable more than once at a time
println!("{}, {}", r1, r2);
```

#### Timeline Diagram (Non-Lexical Lifetimes)

```text
let mut s = String::from("hello");
let r1 = &s;                  ┐
let r2 = &s;                  │ immutable borrows active (read-only)
println!("{} and {}", r1, r2);┘ ← last use: r1 & r2 end here!

let r3 = &mut s;              ┐
r3.push_str("!");             │ exclusive mutable borrow active (safe!)
println!("{}", r3);           ┘
```

---

### 5. Rule 2 in Action: Dangling Reference (Prevented)

-> A reference must **never** outlive the data it points to.

```rust
// ❌ COMPILE ERROR: missing lifetime / dangling reference
fn dangle() -> &String {
    let s = String::from("hello"); // s is created inside dangle()
    &s                             // returning a reference to s...
} // ...but s is DROPPED here! Reference would point to freed memory!

// ✅ FIX: Return ownership directly instead of a reference
fn no_dangle() -> String {
    let s = String::from("hello");
    s // ownership moves out to caller; nothing is dropped early
}
```

#### Diagram

```text
❌ dangle():
   return &s [ptr] ──▶ [FREED HEAP MEMORY]   (blocked by compiler!)

✅ no_dangle():
   s ("hello") ──move──▶ caller owns "hello" (memory stays valid!)
```

---

### Summary Table: References

| Syntax | Type | Read? | Modify? | Multiple Active? | Takes Ownership? |
| ------ | ---- | :---: | :-----: | :--------------: | :--------------: |
| `&x` | Immutable Reference | Yes | No | Yes (unlimited) | No |
| `&mut x` | Mutable Reference | Yes | Yes | No (only 1) | No |
| `x` (by value) | Owned Value | Yes | If `mut` | Only 1 owner | Yes (moves / copies) |

EXAMPLES ------> 
# Borrowing Rules
  ```Rust ❌
  let mut s = String::from("hello");

  let r1 = &mut s;
  let r1 = &mut s;

  println!("{},{}",r1,r2);
  ```
-> This rule violate the first rule of borrowing , which says that we can only have ONE mutable reference to the same data at a time!

  ```Rust ✅
  let mut s = String::from("hello");
  {
    let r1 = &mut s;
  } // r goes out of scope here, so we can make a new reference waith no problems.
  ```
  ```Rust ❌
  let mut s = String::from("hello");

  let r1 = &s;
  let r2 = &s;
  let r3 = &mut &s;

  println!("{},{} and {}",r1,r2,r3);
  ```
-> This would violate the first rule of borrowing, which says that we can either have any number of immutable reference or one single mutable references

  ```Rust ✅
  let mut s = String::from("hello");

  let r1 = &s;
  let r2 = &s;
  println!("{} and {}", r1, r2);
  // Violates r1 and r2 will not be used after this point
  ```
## Example Dangling References

  ```Rust ❌
  fn main () {
    let reference_to_nothing = dangle();
  }

  fn dangle() -> &String {
    let s = String::from("hello");

    &s
  } 
  ```
-> This will violate the second rule which states that references must ALWAYS be valid

  ```Rust ✅
  fn no_dangle() -> String {
    let s = String::from("hello")

    s
  }
  ```
### String vs &str
-> A String is a heap-allocated string type that owns its conents and is mutable .
-> A &str is an immutable sequence os UTF-8 bytes in memory, it does not own the underlying data and is immutabe.
-> Think of &str s a view on a sequence of characters (stored as UTF-8 bytes) in memory .
-> Use &str if you just want to a view of a string .
-> &str is more lightweight and efficent than String
-> Use String if you need to own tha data and be able to mutable it .

### String Literal
-> A string literal is a sequence of characters enclosed in double quotes(")
-> Fixed size,compile-time known sequence of UTF-8 bytes .
-> The type is '&' static str , which indicates the data is stored in static storage, meaning it is throughout the entire lifetime of the program.
-> The data is hardcorded into the executable and stored in read-only memory, meaning they are immutable .

## Example of String slice :->

```RUST
let s = String::from("hello world");

let hello = &s[0..5];
let world = &s[6..11];
```
-> The string slice world points to a sequence of characters stored on the heap.



          s
    name      Value                           Index         value
  ptr         a --------------------------->    0             h
  len         11                                1             e 
  capacity    11                                2             l 
                                                3             l 
        world                                   4             o
    name     Value                              5             
    ptr        a ---------------------------->  6             w
    len        11                               7             o
                                                8             r
                                                9             l
                                                10            d



















