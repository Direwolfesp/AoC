use std::{
    collections::HashSet,
    fmt::{self},
};

#[derive(Debug)]
enum Instruction {
    /// Increases or decreases the accumulator by the value given in the
    /// argument. For example, `acc +7` would increase the accumulator by 7. The
    /// accumulator starts at `0`. After an `acc` instruction, the instruction
    /// immediately below it is executed next.
    Acc(i32),
    /// Jumps to a new instruction relative to itself. The next instruction
    /// to execute is found using the argument as an offset from the jmp
    /// instruction; for example, `jmp +2` would skip the next instruction, `jmp
    /// +1` would continue to the instruction immediately below it, and `jmp
    /// -20` would cause the instruction 20 lines above to be executed next.
    Jmp(i32),
    /// No Operation, it does nothing. The instruction immediately below it is
    /// executed next.
    #[allow(unused)]
    Nop(i32),
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let mut parts = value.trim().split_ascii_whitespace();
        let operation = parts.next().expect("Expected op");

        let arg: i32 = parts
            .next()
            .and_then(|num| num.parse().ok())
            .expect("Invalid operand number");

        match operation {
            "nop" => Self::Nop(arg),
            "acc" => Self::Acc(arg),
            "jmp" => Self::Jmp(arg),
            other => panic!("Invalid instruction '{other}'"),
        }
    }
}

#[derive(Clone, Copy)]
struct Cpu<'a> {
    /// Accumulator
    acc: i32,
    /// Program counter
    pc: usize,
    /// Instruction memory
    instructions: &'a [Instruction],
}

impl<'a> fmt::Display for Cpu<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(acc={}, pc={})", self.acc, self.pc)
    }
}

impl<'a> Iterator for Cpu<'a> {
    type Item = Cpu<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let new = (*self).step()?;
        *self = new;
        Some(new)
    }
}

impl<'a> Cpu<'a> {
    fn new(instructions: &'a [Instruction]) -> Self {
        Self {
            acc: 0,
            pc: 0,
            instructions,
        }
    }

    fn step(self) -> Option<Self> {
        let curr = self.instructions.get(self.pc)?;

        Some(match *curr {
            Instruction::Acc(val) => Self {
                acc: self.acc + val,
                pc: self.pc + 1,
                ..self
            },
            Instruction::Jmp(val) => Self {
                pc: if val.is_negative() {
                    self.pc - val.unsigned_abs() as usize
                } else {
                    self.pc + val as usize
                },
                ..self
            },
            Instruction::Nop(_) => Self {
                pc: self.pc + 1,
                ..self
            },
        })
    }
}

fn parse_instructions(input: &str) -> Vec<Instruction> {
    input.lines().map(Instruction::from).collect()
}

pub fn main() {
    let instructions = parse_instructions(include_str!("../input.txt"));
    let cpu = Cpu::new(&instructions);

    let mut repeated = HashSet::new();
    if let Some(last) = cpu.take_while(|cpu| repeated.insert(cpu.pc)).last() {
        println!("last cpu state is {last}");
    }
}
