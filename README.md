<div align="center">

# 🍻 DrunkLang

**Drink. Puke. Repeat.**

A stack-based esoteric programming language inspired by student parties,<br>
written in Rust 🦀

![Rust](https://img.shields.io/badge/made%20with-Rust-orange?logo=rust)
![License](https://img.shields.io/badge/license-MIT-blue)
![Status](https://img.shields.io/badge/status-still%20standing-yellow)

</div>

---

## What is this?

DrunkLang is what happens when a compilers course meets Friday night.

It looks like a perfectly respectable language: semicolons, curly braces,
functions with parameters. But under the hood it's a stack machine, and every
instruction is a party reference: you **drink** values onto the stack,
**puke** them off, loop in **rounds**, raise a **toast** to define a function
and **go home** when it's time to return.

And just like at a real party, **your program can black out at any moment.**
The more it drinks, the more likely it is to end the night face down on the floor.

```
// hello.drunk
drink "Hello, World! 🍺";
shout;
last_call;
```

```console
$ drunk run hello.drunk
Hello, World! 🍺
```

---

## Installation

You'll need [Rust](https://rustup.rs) installed.

```console
git clone https://github.com/qeekuu/DrunkLang.git
cd DrunkLang
cargo install --path crates/drunk-cli
```

Then run any `.drunk` file:

```console
drunk run examples/fizzbuzz.drunk
```

### Commands

| Command                 | What it does                                              |
|-------------------------|-----------------------------------------------------------|
| `drunk run <file>`      | Run a program                                             |
| `drunk tokenize <file>` | Show the tokens the lexer sees, one per line (for debugging) |
| `drunk dial`            | Interactive REPL for late-night experiments               |

Options for `drunk run`:

| Flag         | What it does                                                    |
|--------------|-----------------------------------------------------------------|
| `--sober`    | Designated driver mode: no random blackouts (great for tests)   |
| `--seed N`   | Fix the random seed, so the same blackout happens every time    |

Run `drunk --help` or `drunk <command> --help` for details.

---

## The basics

Every instruction ends with a **semicolon**. Forget one and the interpreter
will remind you that you didn't finish your drink. Blocks (loops, conditions,
functions) go inside **curly braces**. You can put several instructions on one
line, which comes in handy for short stack sequences:

```
drink 2; drink 3; refill; shout;    // 5
```

Most instructions work on **the stack**, which you can think of as your
stomach: things go in on top, and the last thing in is the first thing out.

| Type    | Example                | Notes                                         |
|---------|------------------------|-----------------------------------------------|
| Integer | `42`, `-7`, `0`        | 64-bit signed                                 |
| Float   | `3.5`, `-0.25`         | 64-bit floating point                         |
| String  | `"cheers"`             | supports `\n`, `\t`, `\"`, `\\`; may span lines |

A few rules for numbers, so you don't embarrass yourself at the bar:

- No leading zeros: `007` is a typo, not James Bond. `0` and `0.5` are fine.
- A float needs digits on both sides of the dot: `3.` and `.5` won't be served.
- The minus sign sticks to the number: `-7` is a number, `- 7` is an error.
  (Subtraction is `spill`, there is no `-` operator.)
- A number can't be glued to a word: `5drink` is an error, `5 drink` is fine.

**Truthiness:** `0` and `""` are falsy (sober). Everything else is truthy (drunk).

**Names** of variables and toasts use ASCII letters, digits and `_`, and can't
start with a digit. They are case-sensitive (`acc` and `Acc` are different),
and keywords like `drink` or `round` are reserved.

Comments start with `//` and are pure gossip: the interpreter ignores them.

---

## 💀 Blackouts

Every program has a **blood alcohol level (BAC)**, measured in promille (‰).
It depends on how much is currently in its stomach: **every value on the stack
adds 0.2‰.** Puke something up and your BAC goes down. Wake up with a
`hangover` and you're back to 0.0‰.

Before every instruction, the interpreter rolls the dice. If you lose, the
program **blacks out**: it panics and shuts down on the spot, no matter what
it was doing.

| BAC        | Stack depth | Blackout chance per instruction | Status                       |
|------------|-------------|---------------------------------|------------------------------|
| < 1.0‰     | 0–4         | 0.01%                           | Sober-ish. Could still trip on the stairs. |
| 1.0–1.9‰   | 5–9         | 0.1%                            | Tipsy                        |
| 2.0–2.9‰   | 10–14       | 1%                              | Dancing on the table         |
| 3.0–3.9‰   | 15–19       | 5%                              | Hugging the toilet           |
| ≥ 4.0‰     | 20+         | 25%                             | Call an ambulance 🚑         |

When it happens, you'll see something like this:

```
💀 BLACKOUT at line 42 (BAC 3.4‰)
   Your program passed out on the bathroom floor and won't be continuing.
   Last thing on the stack: "FizzBuzz"

thread 'main' panicked at 'zgon'
```

The program exits with code `101`, just like any other Rust panic.

Moral of the story: keep your stack small, clean up after yourself, and
if you need your code to actually finish, run it with `--sober`.

---

## Language reference

### 🥃 The stack

| Keyword         | Stack effect        | What it does                                   |
|-----------------|---------------------|------------------------------------------------|
| `drink x;`      | `→ x`               | Push a value or variable onto the stack        |
| `puke;`         | `a →`               | Pop the top value and throw it away            |
| `sip;`          | `a → a`             | Print the top value without removing it        |
| `double;`       | `a → a a`           | Duplicate the top value ("make it a double")   |
| `cheers;`       | `a b → b a`         | Swap the two top values (clink glasses)        |
| `hangover;`     | `… →`               | Clear the whole stack. Everything is gone.     |
| `breathalyzer;` | (no change)         | Print your current BAC                         |

### 💸 Paying the bill (arithmetic)

| Keyword       | Stack effect        | Meaning        | Why                                            |
|---------------|---------------------|----------------|------------------------------------------------|
| `refill;`     | `a b → a+b`         | Addition       | A refill means more in the glass               |
| `spill;`      | `a b → a-b`         | Subtraction    | You spilled some, now there's less             |
| `buy_round;`  | `a b → a*b`         | Multiplication | One drink times everyone at the table          |
| `split_bill;` | `a b → a/b`         | Division       | Splitting the bill between friends             |
| `tip;`        | `a b → a%b`         | Modulo         | Whatever doesn't split evenly goes on the tip  |

### 🍹 Mixing (strings)

| Keyword  | Stack effect        | What it does                                   |
|----------|---------------------|------------------------------------------------|
| `mix;`   | `a b → ab`          | Glue two values together into a string         |

`drink "round "; drink 3; mix;` gives `"round 3"`.

### ⚖️ Comparing

| Keyword      | Stack effect        | Meaning                                        |
|--------------|---------------------|------------------------------------------------|
| `same;`      | `a b → a==b`        | `1` if equal, `0` otherwise                    |
| `stronger;`  | `a b → a>b`         | `1` if `a` is greater than `b`                 |
| `weaker;`    | `a b → a<b`         | `1` if `a` is less than `b`                    |
| `nah;`       | `a → !a`            | Logical not                                    |

### 🫗 Variables

| Keyword     | Stack effect        | What it does                                   |
|-------------|---------------------|------------------------------------------------|
| `pour x;`   | `a →`               | Pop the top value into variable `x`            |
| `drink x;`  | `→ x`               | Push the value of variable `x`                 |

Variables don't count towards your BAC, so pouring things into a glass
is a good way to sober up your stack.

### 🔁 Rounds (loops)

```
round 5 {
    drink "another one!"; shout;
}
```

| Keyword           | What it does                                             |
|-------------------|----------------------------------------------------------|
| `round n { … }`   | Repeat the body `n` times (`n` is a number or variable)  |
| `round { … }`     | Keep going all night, until someone calls `cut_off`      |
| `tab;`            | Push the current round number (starts at `0`)            |
| `cut_off;`        | The bartender stops serving you: break out of the loop   |
| `next_round;`     | Skip the rest of this round: continue                    |

### 🤔 Decisions

```
drink age; drink 18; weaker;
if_sober {
    drink "Orange juice for you."; shout;
} else {
    drink "Welcome in!"; shout;
}
```

`if_sober` pops a value off the stack and runs the first block if it's truthy,
otherwise the `else` block (which is optional).

### 🥂 Toasts (functions)

```
toast greet(name) {
    drink "Na zdrowie, "; drink name; mix; shout;
}

raise greet("Kasia");    // Na zdrowie, Kasia
```

| Keyword                      | What it does                                         |
|------------------------------|------------------------------------------------------|
| `toast name(a, b) { … }`     | Define a function with parameters                    |
| `raise name(x, y);`          | Call it with arguments (numbers, strings, variables) |
| `go_home x;`                 | Return `x`: it lands on the caller's stack           |
| `go_home;`                   | Leave early without returning anything               |

Parameters and variables poured inside a toast are local to it. The stack,
however, is shared: what you drink inside a toast stays in your stomach
after you go home.

### 📢 Input and output

| Keyword     | What it does                                                  |
|-------------|---------------------------------------------------------------|
| `shout;`    | Pop the top value and print it with a newline                 |
| `listen;`   | Read a line from input and push it (as a number if it is one) |

### 🚪 Ending the night

| Keyword           | What it does                                       |
|-------------------|----------------------------------------------------|
| `pass_out "msg";` | Crash on purpose with your own error message       |
| `last_call;`      | End the program immediately (and peacefully)       |

---

## Examples

### FizzBuzz, the original drinking game

```
// fizzbuzz.drunk
round 100 {
    tab; drink 1; refill; pour n;

    drink n; drink 15; tip; nah;
    if_sober { drink "FizzBuzz"; shout; next_round; }

    drink n; drink 3; tip; nah;
    if_sober { drink "Fizz"; shout; next_round; }

    drink n; drink 5; tip; nah;
    if_sober { drink "Buzz"; shout; next_round; }

    drink n; shout;
}
```

### Factorial

```
// factorial.drunk
toast factorial(n) {
    drink 1;
    pour acc;

    round n {
        drink acc;
        tab; drink 1; refill;
        buy_round;
        pour acc;
    }

    go_home acc;
}

raise factorial(5);
shout;    // 120
```

### Splitting the bill

```
// bill.drunk
toast split(total, friends) {
    drink "Everyone pays ";
    drink total; drink friends; split_bill;
    mix; shout;

    drink "Tip for the bartender: ";
    drink total; drink friends; tip;
    mix; shout;
}

raise split(187, 4);
```

### Bottles on the wall

```
// bottles.drunk
drink 10; pour beers;

round {
    drink beers; drink 0; same;
    if_sober {
        drink "No more bottles. Last call! 🍺"; shout;
        cut_off;
    }

    drink beers; drink " bottles on the wall"; mix; shout;
    drink beers; drink 1; spill; pour beers;
}
```

### Peer pressure (guaranteed blackout)

```
// peer_pressure.drunk
// Never puke, never stop. See how far you get.
round {
    drink "one more!";
    breathalyzer;
}
```

---

## Error messages

DrunkLang tries to be helpful when things go wrong, in its own way:

```
💥 line 3: Missing ';'. You didn't finish your drink.
💥 line 5: You can't puke on an empty stomach (stack underflow)
💥 line 7: Who is 'kasia'? Nobody poured that (undefined variable)
💥 line 12: Splitting the bill between zero people (division by zero)
💥 line 15: Can't raise a toast to 'birthday', nobody wrote one (unknown function)
💥 line 18: 'factorial' wants 1 drink, you gave it 3 (wrong number of arguments)
💥 line 20: Unexpected '}'. Are you seeing double?
💥 line 31: The party never ended: missing '}' for the round opened on line 9
```

---

## Roadmap

- [x] Lexer (`drunk tokenize`)
- [ ] Parser
- [ ] Interpreter
- [ ] Random blackouts with `--sober` and `--seed`
- [ ] Friendly (and drunk) error messages
- [ ] `hold_my_beer { … } oops { … }` for error handling
- [ ] `drunk dial`: an interactive REPL for late-night experiments
- [ ] Syntax highlighting for VS Code

---

## Contributing

Pull requests are welcome! Open an issue first if you have an idea for a new
keyword: the bar for new syntax is low, but it has to be funny.

---

## License

[MIT](LICENSE)

<div align="center">

*Please program responsibly. 🍻*

</div>
