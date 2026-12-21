use crate::asm;
use std::io;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum PrivilegeMode {
	User = 0,
	Supervisor = 1,
	Machine = 3
}

#[derive(Debug)]
pub struct Cpu {
	pub x: [u64; 32],
	pub csrs: [u64; 4096],
	pub pc: u64,
	pub mem: Vec<u8>,
	pub reservation: Option<u64>,
	pub privilege: PrivilegeMode
}

impl Cpu {
	pub fn new(mem: Vec<u8>) -> Cpu {
		Cpu{ x: [0; 32], csrs: [0; 4096], pc: 0, mem: mem, reservation: None, privilege: PrivilegeMode::Machine }
	}

	pub fn run(&mut self) {
		loop {
			let mut len: u64 = 0;
			let raw: u32 = Instruction::fetch_instruction(&self.mem, self.pc, &mut len);
			let instr: Instruction = Instruction::decode_instruction(raw);
			println!("pc={:#06x}  raw={:#010x}  {:?}", &self.pc, raw, instr);

			if Instruction::execute_instruction(&mut self.x, &mut self.csrs, &mut self.mem, &mut self.pc, &mut self.reservation, &mut self.privilege, instr, len) {
				break;
			}
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Instruction {
	// ---- R-type: rd = rs1 <op> rs2 ----
	Add  { rd: usize, rs1: usize, rs2: usize },
	Sub  { rd: usize, rs1: usize, rs2: usize },
	Sll  { rd: usize, rs1: usize, rs2: usize },
	Slt  { rd: usize, rs1: usize, rs2: usize },
	Sltu { rd: usize, rs1: usize, rs2: usize },
	Xor  { rd: usize, rs1: usize, rs2: usize },
	Srl  { rd: usize, rs1: usize, rs2: usize },
	Sra  { rd: usize, rs1: usize, rs2: usize },
	Or   { rd: usize, rs1: usize, rs2: usize },
	And  { rd: usize, rs1: usize, rs2: usize },

	// ---- M: multiply / divide ----
	Mul    { rd: usize, rs1: usize, rs2: usize },
	Mulh   { rd: usize, rs1: usize, rs2: usize },
	Mulhsu { rd: usize, rs1: usize, rs2: usize },
	Mulhu  { rd: usize, rs1: usize, rs2: usize },
	Div    { rd: usize, rs1: usize, rs2: usize },
	Divu   { rd: usize, rs1: usize, rs2: usize },
	Rem    { rd: usize, rs1: usize, rs2: usize },
	Remu   { rd: usize, rs1: usize, rs2: usize },

	// ---- I-type arithmetic: rd = rs1 <op> imm ----
	Addi  { rd: usize, rs1: usize, imm: i64 },
	Slti  { rd: usize, rs1: usize, imm: i64 },
	Sltiu { rd: usize, rs1: usize, imm: i64 },
	Xori  { rd: usize, rs1: usize, imm: i64 },
	Ori   { rd: usize, rs1: usize, imm: i64 },
	Andi  { rd: usize, rs1: usize, imm: i64 },
	Slli  { rd: usize, rs1: usize, shamt: u32 },
	Srli  { rd: usize, rs1: usize, shamt: u32 },
	Srai  { rd: usize, rs1: usize, shamt: u32 },

	// ---- Loads: rd = mem[rs1 + imm] ----
	Lb  { rd: usize, rs1: usize, imm: i64 },
	Lh  { rd: usize, rs1: usize, imm: i64 },
	Lw  { rd: usize, rs1: usize, imm: i64 },
	Ld  { rd: usize, rs1: usize, imm: i64 }, // RV64
	Lbu { rd: usize, rs1: usize, imm: i64 },
	Lhu { rd: usize, rs1: usize, imm: i64 },
	Lwu { rd: usize, rs1: usize, imm: i64 }, // RV64

	// ---- Stores: mem[rs1 + imm] = rs2 ----
	Sb { rs1: usize, rs2: usize, imm: i64 },
	Sh { rs1: usize, rs2: usize, imm: i64 },
	Sw { rs1: usize, rs2: usize, imm: i64 },
	Sd { rs1: usize, rs2: usize, imm: i64 }, // RV64

	// ---- Branches: if (rs1 <cmp> rs2) pc += offset ----
	Beq  { rs1: usize, rs2: usize, offset: i64 },
	Bne  { rs1: usize, rs2: usize, offset: i64 },
	Blt  { rs1: usize, rs2: usize, offset: i64 },
	Bge  { rs1: usize, rs2: usize, offset: i64 },
	Bltu { rs1: usize, rs2: usize, offset: i64 },
	Bgeu { rs1: usize, rs2: usize, offset: i64 },

	// ---- Jumps ----
	Jal  { rd: usize, offset: i64 },
	Jalr { rd: usize, rs1: usize, imm: i64 },

	// ---- Upper immediates (imm is the finished value, already shifted left by 12) ----
	Lui   { rd: usize, imm: i64 },
	Auipc { rd: usize, imm: i64 },

	// ---- RV64: 32-bit math, result sign-extended to 64 bits ----
	Addiw { rd: usize, rs1: usize, imm: i64 },
	Slliw { rd: usize, rs1: usize, shamt: u32 },
	Srliw { rd: usize, rs1: usize, shamt: u32 },
	Sraiw { rd: usize, rs1: usize, shamt: u32 },
	Addw  { rd: usize, rs1: usize, rs2: usize },
	Subw  { rd: usize, rs1: usize, rs2: usize },
	Sllw  { rd: usize, rs1: usize, rs2: usize },
	Srlw  { rd: usize, rs1: usize, rs2: usize },
	Sraw  { rd: usize, rs1: usize, rs2: usize },
	Mulw  { rd: usize, rs1: usize, rs2: usize },
	Divw  { rd: usize, rs1: usize, rs2: usize },
	Divuw { rd: usize, rs1: usize, rs2: usize },
	Remw  { rd: usize, rs1: usize, rs2: usize },
	Remuw { rd: usize, rs1: usize, rs2: usize },

	// ---- A: atomics, size is 4 for .W and 8 for .D ----
	Lr  { rd: usize, rs1: usize, size: usize },
	Sc  { rd: usize, rs1: usize, rs2: usize, size: usize },
	Amo { rd: usize, rs1: usize, rs2: usize, size: usize, op: AmoOp },

	// ---- System ----
	Ecall,
	Ebreak,
	Fence,
	// ---- Csr -----
	Csrrw  { rd: usize, csr: usize, rs1: usize },
	Csrrs  { rd: usize, csr: usize, rs1: usize },
	Csrrc  { rd: usize, csr: usize, rs1: usize },
	Csrrwi { rd: usize, csr: usize, uimm: u8 },
	Csrrsi { rd: usize, csr: usize, uimm: u8 },
	Csrrci { rd: usize, csr: usize, uimm: u8 },

	Illegal(u32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AmoOp { Swap, Add, Xor, And, Or, Min, Max, Minu, Maxu }

//_____________________-helpers__________________________
fn sign_extend(value: u32, bits: u32) -> i64 {
	let shift = 64 - bits;
	((value as i64) << shift) >> shift
}

// Reads `size` bytes (1, 2, 4 or 8) from memory, little-endian.
fn read(mem: &[u8], addr: u64, size: usize) -> u64 {
	let a = addr as usize;
	let mut bytes = [0u8; 8];
	bytes[..size].copy_from_slice(&mem[a..a + size]);
	u64::from_le_bytes(bytes)
}

// Writes the lowest `size` bytes (1, 2, 4 or 8) of `value` to memory, little-endian.
fn write(mem: &mut [u8], addr: u64, size: usize, value: u64) {
	let a = addr as usize;
	mem[a..a + size].copy_from_slice(&value.to_le_bytes()[..size]);
}

// grabs bits hi..lo and moves them down to bit 0
fn field(value: u32, hi: u32, lo: u32) -> u32 {
	asm::I(value)(hi as usize, lo as usize)
}

// atomics have to be aligned; we don't have traps yet so just panic like Illegal
fn aligned(addr: u64, size: usize) -> u64 {
	if addr % size as u64 != 0 {
		panic!("misaligned atomic access at {:#x}", addr);
	}
	addr
}

// the .W atomics load 32 bits and sign-extend them, same as lw
fn amo_extend(value: u64, size: usize) -> u64 {
	if size == 4 { value as i32 as u64 } else { value }
}

fn read_csr(csrs: &[u64; 4096], privilege: PrivilegeMode, csr: usize) -> u64 {
	// wip figure out this stuff
	0
}

fn write_csr(csrs: &[u64; 4096], privilege: PrivilegeMode, csr: usize, val: u64) {
}

impl Instruction {
	// low 2 bits == 0b11 means a normal 4-byte instruction, anything else is a 2-byte compressed one
	pub fn fetch_instruction(mem: &[u8], pc: u64, len: &mut u64) -> u32 {
		let a = pc as usize;
		*len = if mem.get(a).is_some_and(|b| b & 0b11 != 0b11) { 2 } else { 4 };
		if a + *len as usize > mem.len() {
			panic!("instruction too short at pc {:#x}", pc);
		}
		read(mem, pc, *len as usize) as u32
	}

	pub fn decode_instruction(instr: u32) -> Instruction {
		if instr & 0b11 != 0b11 {
			return Instruction::decode_compressed(instr);
		}

		// These fields sit in the same bits in every format, so pull them out once.
		// An instruction that doesn't use one of them just ignores it.
		let opcode = instr & 0x7F;
		let rd = ((instr >> 7) & 0x1F) as usize;
		let funct3 = (instr >> 12) & 0x7;
		let rs1 = ((instr >> 15) & 0x1F) as usize;
		let rs2 = ((instr >> 20) & 0x1F) as usize;
		let funct7 = instr >> 25;
		// I-type immediate: used by arithmetic, loads, jalr and addiw
		let imm_i = sign_extend(instr >> 20, 12);

		let csr = (instr >> 20) as usize;
		let uimm = field(rs1 as u32, 4, 0) as u8;

		match opcode {
			// ---------- R-type: ADD ... AND, plus M (MUL ... REMU) which uses funct7 = 0x01 ----------
			0b0110011 => match (funct3, funct7) {
				(0x0, 0x00) => Instruction::Add { rd, rs1, rs2 },
				(0x0, 0x20) => Instruction::Sub { rd, rs1, rs2 },
				(0x1, 0x00) => Instruction::Sll { rd, rs1, rs2 },
				(0x2, 0x00) => Instruction::Slt { rd, rs1, rs2 },
				(0x3, 0x00) => Instruction::Sltu { rd, rs1, rs2 },
				(0x4, 0x00) => Instruction::Xor { rd, rs1, rs2 },
				(0x5, 0x00) => Instruction::Srl { rd, rs1, rs2 },
				(0x5, 0x20) => Instruction::Sra { rd, rs1, rs2 },
				(0x6, 0x00) => Instruction::Or { rd, rs1, rs2 },
				(0x7, 0x00) => Instruction::And { rd, rs1, rs2 },
				(0x0, 0x01) => Instruction::Mul { rd, rs1, rs2 },
				(0x1, 0x01) => Instruction::Mulh { rd, rs1, rs2 },
				(0x2, 0x01) => Instruction::Mulhsu { rd, rs1, rs2 },
				(0x3, 0x01) => Instruction::Mulhu { rd, rs1, rs2 },
				(0x4, 0x01) => Instruction::Div { rd, rs1, rs2 },
				(0x5, 0x01) => Instruction::Divu { rd, rs1, rs2 },
				(0x6, 0x01) => Instruction::Rem { rd, rs1, rs2 },
				(0x7, 0x01) => Instruction::Remu { rd, rs1, rs2 },
				_ => Instruction::Illegal(instr),
			},

			// ---------- I-type arithmetic: ADDI, SLTI, ... SLLI, SRLI, SRAI ----------
			0b0010011 => {
				// RV64: shift amounts go up to 63, so shamt is 6 bits (25:20)
				// and the bits above it (31:26) are called funct6.
				let shamt = (instr >> 20) & 0x3F;
				let funct6 = instr >> 26;

				match funct3 {
					0x0 => Instruction::Addi { rd, rs1, imm: imm_i },
					0x2 => Instruction::Slti { rd, rs1, imm: imm_i },
					0x3 => Instruction::Sltiu { rd, rs1, imm: imm_i },
					0x4 => Instruction::Xori { rd, rs1, imm: imm_i },
					0x6 => Instruction::Ori { rd, rs1, imm: imm_i },
					0x7 => Instruction::Andi { rd, rs1, imm: imm_i },
					0x1 if funct6 == 0x00 => Instruction::Slli { rd, rs1, shamt },
					0x5 if funct6 == 0x00 => Instruction::Srli { rd, rs1, shamt },
					0x5 if funct6 == 0x10 => Instruction::Srai { rd, rs1, shamt },
					_ => Instruction::Illegal(instr),
				}
			}

			// ---------- I-type loads: LB, LH, LW, LD, LBU, LHU, LWU ----------
			0b0000011 => match funct3 {
				0x0 => Instruction::Lb { rd, rs1, imm: imm_i },
				0x1 => Instruction::Lh { rd, rs1, imm: imm_i },
				0x2 => Instruction::Lw { rd, rs1, imm: imm_i },
				0x3 => Instruction::Ld { rd, rs1, imm: imm_i },
				0x4 => Instruction::Lbu { rd, rs1, imm: imm_i },
				0x5 => Instruction::Lhu { rd, rs1, imm: imm_i },
				0x6 => Instruction::Lwu { rd, rs1, imm: imm_i },
				_ => Instruction::Illegal(instr),
			},

			// ---------- S-type stores: SB, SH, SW, SD ----------
			0b0100011 => {
				// imm[11:5] is in bits 31:25, imm[4:0] is in bits 11:7
				let imm = sign_extend(((instr >> 25) << 5) | ((instr >> 7) & 0x1F), 12);

				match funct3 {
					0x0 => Instruction::Sb { rs1, rs2, imm },
					0x1 => Instruction::Sh { rs1, rs2, imm },
					0x2 => Instruction::Sw { rs1, rs2, imm },
					0x3 => Instruction::Sd { rs1, rs2, imm },
					_ => Instruction::Illegal(instr),
				}
			}

			// ---------- B-type branches: BEQ, BNE, BLT, BGE, BLTU, BGEU ----------
			0b1100011 => {
				let imm12 = (instr >> 31) & 0x1;
				let imm11 = (instr >> 7) & 0x1;
				let imm10_5 = (instr >> 25) & 0x3F;
				let imm4_1 = (instr >> 8) & 0xF;
				let offset = sign_extend((imm12 << 12) | (imm11 << 11) | (imm10_5 << 5) | (imm4_1 << 1), 13);

				match funct3 {
					0x0 => Instruction::Beq { rs1, rs2, offset },
					0x1 => Instruction::Bne { rs1, rs2, offset },
					0x4 => Instruction::Blt { rs1, rs2, offset },
					0x5 => Instruction::Bge { rs1, rs2, offset },
					0x6 => Instruction::Bltu { rs1, rs2, offset },
					0x7 => Instruction::Bgeu { rs1, rs2, offset },
					_ => Instruction::Illegal(instr),
				}
			}

			// ---------- JAL (J-type) ----------
			0b1101111 => {
				let imm20 = (instr >> 31) & 0x1;
				let imm19_12 = (instr >> 12) & 0xFF;
				let imm11 = (instr >> 20) & 0x1;
				let imm10_1 = (instr >> 21) & 0x3FF;
				let offset = sign_extend((imm20 << 20) | (imm19_12 << 12) | (imm11 << 11) | (imm10_1 << 1), 21);

				Instruction::Jal { rd, offset }
			}

			// ---------- JALR (I-type) ----------
			0b1100111 => match funct3 {
				0x0 => Instruction::Jalr { rd, rs1, imm: imm_i },
				_ => Instruction::Illegal(instr),
			},

			// ---------- U-type: LUI, AUIPC ----------
			// The immediate is bits 31:12 with zeros below; `as i32 as i64` sign-extends it.
			0b0110111 => Instruction::Lui { rd, imm: (instr & 0xFFFF_F000) as i32 as i64 },
			0b0010111 => Instruction::Auipc { rd, imm: (instr & 0xFFFF_F000) as i32 as i64 },

			// ---------- RV64: ADDIW, SLLIW, SRLIW, SRAIW ----------
			0b0011011 => {
				// the W shifts only shift a 32-bit value, so shamt stays 5 bits
				let shamt = (instr >> 20) & 0x1F;

				match (funct3, funct7) {
					(0x0, _) => Instruction::Addiw { rd, rs1, imm: imm_i },
					(0x1, 0x00) => Instruction::Slliw { rd, rs1, shamt },
					(0x5, 0x00) => Instruction::Srliw { rd, rs1, shamt },
					(0x5, 0x20) => Instruction::Sraiw { rd, rs1, shamt },
					_ => Instruction::Illegal(instr),
				}
			}

			// ---------- RV64: ADDW, SUBW, SLLW, SRLW, SRAW, plus MULW ... REMUW ----------
			0b0111011 => match (funct3, funct7) {
				(0x0, 0x00) => Instruction::Addw { rd, rs1, rs2 },
				(0x0, 0x20) => Instruction::Subw { rd, rs1, rs2 },
				(0x1, 0x00) => Instruction::Sllw { rd, rs1, rs2 },
				(0x5, 0x00) => Instruction::Srlw { rd, rs1, rs2 },
				(0x5, 0x20) => Instruction::Sraw { rd, rs1, rs2 },
				(0x0, 0x01) => Instruction::Mulw { rd, rs1, rs2 },
				(0x4, 0x01) => Instruction::Divw { rd, rs1, rs2 },
				(0x5, 0x01) => Instruction::Divuw { rd, rs1, rs2 },
				(0x6, 0x01) => Instruction::Remw { rd, rs1, rs2 },
				(0x7, 0x01) => Instruction::Remuw { rd, rs1, rs2 },
				_ => Instruction::Illegal(instr),
			},

			// ---------- A: LR, SC and the AMOs, bits 31:27 say which one ----------
			0b0101111 if funct3 == 0x2 || funct3 == 0x3 => {
				let size = if funct3 == 0x2 { 4 } else { 8 };
				let amo = |op| Instruction::Amo { rd, rs1, rs2, size, op };

				match instr >> 27 {
					0x02 if rs2 == 0 => Instruction::Lr { rd, rs1, size },
					0x03 => Instruction::Sc { rd, rs1, rs2, size },
					0x01 => amo(AmoOp::Swap),
					0x00 => amo(AmoOp::Add),
					0x04 => amo(AmoOp::Xor),
					0x0C => amo(AmoOp::And),
					0x08 => amo(AmoOp::Or),
					0x10 => amo(AmoOp::Min),
					0x14 => amo(AmoOp::Max),
					0x18 => amo(AmoOp::Minu),
					0x1C => amo(AmoOp::Maxu),
					_ => Instruction::Illegal(instr),
				}
			}

			// ---------- FENCE ----------
			0b0001111 => match funct3 {
				0x0 => Instruction::Fence,
				_ => Instruction::Illegal(instr),
			},

			// ---------- CSR AND (SYSTEM: ECALL, EBREAK) ----------
			0b1110011 => match (funct3, instr >> 20) {
				(0x0, 0x0) if rd == 0 && rs1 == 0 => Instruction::Ecall,
				(0x0, 0x1) if rd == 0 && rs1 == 0 => Instruction::Ebreak,
				(0x1, _)   => Instruction::Csrrw { rd, csr, rs1 },
				(0x2, _)   => Instruction::Csrrs { rd, csr, rs1 },
				(0x3, _)   => Instruction::Csrrc { rd, csr, rs1 },
				(0x5, _)   => Instruction::Csrrwi { rd, csr, uimm },
				(0x6, _)   => Instruction::Csrrsi { rd, csr, uimm },
				(0x7, _)   => Instruction::Csrrci { rd, csr, uimm },
				_ => Instruction::Illegal(instr),
			},

			_ => Instruction::Illegal(instr),
		}
	}

	// every compressed instruction is just a shorter way to write a normal one,
	// so we decode it straight into that. The _p registers are 3 bits and mean x8..x15.
	fn decode_compressed(c: u32) -> Instruction {
		use Instruction::*;

		let funct3 = field(c, 15, 13);
		let rd = field(c, 11, 7) as usize;
		let rs2 = field(c, 6, 2) as usize;
		let rs1_p = 8 + field(c, 9, 7) as usize;
		let rs2_p = 8 + field(c, 4, 2) as usize;
		let imm6 = sign_extend(field(c, 12, 12) << 5 | field(c, 6, 2), 6);
		let shamt = field(c, 12, 12) << 5 | field(c, 6, 2);
		let off_w = (field(c, 12, 10) << 3 | field(c, 6, 6) << 2 | field(c, 5, 5) << 6) as i64;
		let off_d = (field(c, 12, 10) << 3 | field(c, 6, 5) << 6) as i64;

		match (c & 0b11, funct3) {
			// ---------- quadrant 0: ADDI4SPN, loads and stores ----------
			(0b00, 0x0) => {
				let imm = (field(c, 12, 11) << 4 | field(c, 10, 7) << 6 | field(c, 6, 6) << 2 | field(c, 5, 5) << 3) as i64;
				if imm == 0 { Illegal(c) } else { Addi { rd: rs2_p, rs1: 2, imm } }
			}
			(0b00, 0x2) => Lw { rd: rs2_p, rs1: rs1_p, imm: off_w },
			(0b00, 0x3) => Ld { rd: rs2_p, rs1: rs1_p, imm: off_d },
			(0b00, 0x6) => Sw { rs1: rs1_p, rs2: rs2_p, imm: off_w },
			(0b00, 0x7) => Sd { rs1: rs1_p, rs2: rs2_p, imm: off_d },

			// ---------- quadrant 1: immediates, math, jumps, branches ----------
			(0b01, 0x0) => Addi { rd, rs1: rd, imm: imm6 },
			(0b01, 0x1) if rd != 0 => Addiw { rd, rs1: rd, imm: imm6 },
			(0b01, 0x2) => Addi { rd, rs1: 0, imm: imm6 },
			(0b01, 0x3) if rd == 2 => {
				let imm = sign_extend(field(c, 12, 12) << 9 | field(c, 6, 6) << 4 | field(c, 5, 5) << 6
				| field(c, 4, 3) << 7 | field(c, 2, 2) << 5, 10);
				if imm == 0 { Illegal(c) } else { Addi { rd: 2, rs1: 2, imm } }
			}
			(0b01, 0x3) if imm6 != 0 => Lui { rd, imm: imm6 << 12 },
			(0b01, 0x4) => match (field(c, 11, 10), field(c, 12, 12), field(c, 6, 5)) {
				(0b00, _, _) => Srli { rd: rs1_p, rs1: rs1_p, shamt },
				(0b01, _, _) => Srai { rd: rs1_p, rs1: rs1_p, shamt },
				(0b10, _, _) => Andi { rd: rs1_p, rs1: rs1_p, imm: imm6 },
				(0b11, 0, 0b00) => Sub { rd: rs1_p, rs1: rs1_p, rs2: rs2_p },
				(0b11, 0, 0b01) => Xor { rd: rs1_p, rs1: rs1_p, rs2: rs2_p },
				(0b11, 0, 0b10) => Or { rd: rs1_p, rs1: rs1_p, rs2: rs2_p },
				(0b11, 0, 0b11) => And { rd: rs1_p, rs1: rs1_p, rs2: rs2_p },
				(0b11, 1, 0b00) => Subw { rd: rs1_p, rs1: rs1_p, rs2: rs2_p },
				(0b11, 1, 0b01) => Addw { rd: rs1_p, rs1: rs1_p, rs2: rs2_p },
				_ => Illegal(c),
			},
			(0b01, 0x5) => {
				let offset = sign_extend(field(c, 12, 12) << 11 | field(c, 11, 11) << 4 | field(c, 10, 9) << 8
				| field(c, 8, 8) << 10 | field(c, 7, 7) << 6 | field(c, 6, 6) << 7
				| field(c, 5, 3) << 1 | field(c, 2, 2) << 5, 12);
				Jal { rd: 0, offset }
			}
			(0b01, 0x6 | 0x7) => {
				let offset = sign_extend(field(c, 12, 12) << 8 | field(c, 11, 10) << 3 | field(c, 6, 5) << 6
				| field(c, 4, 3) << 1 | field(c, 2, 2) << 5, 9);
				if funct3 == 0x6 { Beq { rs1: rs1_p, rs2: 0, offset } } else { Bne { rs1: rs1_p, rs2: 0, offset } }
			}

			// ---------- quadrant 2: SLLI, sp loads/stores, MV, ADD, JR, JALR ----------
			(0b10, 0x0) => Slli { rd, rs1: rd, shamt },
			(0b10, 0x2) if rd != 0 => Lw { rd, rs1: 2, imm: (field(c, 12, 12) << 5 | field(c, 6, 4) << 2 | field(c, 3, 2) << 6) as i64 },
			(0b10, 0x3) if rd != 0 => Ld { rd, rs1: 2, imm: (field(c, 12, 12) << 5 | field(c, 6, 5) << 3 | field(c, 4, 2) << 6) as i64 },
			(0b10, 0x4) => match (field(c, 12, 12), rd, rs2) {
				(0, 0, 0) => Illegal(c),
				(0, _, 0) => Jalr { rd: 0, rs1: rd, imm: 0 },
				(0, _, _) => Add { rd, rs1: 0, rs2 },
				(1, 0, 0) => Ebreak,
				(1, _, 0) => Jalr { rd: 1, rs1: rd, imm: 0 },
				_ => Add { rd, rs1: rd, rs2 },
			},
			(0b10, 0x6) => Sw { rs1: 2, rs2, imm: (field(c, 12, 9) << 2 | field(c, 8, 7) << 6) as i64 },
			(0b10, 0x7) => Sd { rs1: 2, rs2, imm: (field(c, 12, 10) << 3 | field(c, 9, 7) << 6) as i64 },

			_ => Illegal(c),
		}
	}


	// len comes from fetch (2 or 4), we need it for the next pc and for the jal/jalr return address
	pub fn execute_instruction(x: &mut [u64; 32], csrs: &mut [u64; 4096], mem: &mut [u8], pc: &mut u64, reservation: &mut Option<u64>, privilege: &mut PrivilegeMode,
	                           instr: Instruction, len: u64) -> bool {
		let cur_pc: u64 = *pc;
		let mut next_pc: u64 = cur_pc.wrapping_add(len);
		let mut halt = false;

		// Two casting rules used everywhere below:
		//   imm as u64          an i64 keeps its bits, so -1 becomes 0xFFFF_FFFF_FFFF_FFFF
		//   value as i32 as u64 "take the low 32 bits as a signed number, then widen to 64"

		// No `_ =>` arm on purpose: if you add a variant to the enum and forget
		// to handle it here, the compiler gives an error.
		match instr {
			// ---------- R-type ----------
			// RV64: shift amounts are the low 6 bits (0..63), signed compares use i64
			Instruction::Add { rd, rs1, rs2 } => x[rd] = x[rs1].wrapping_add(x[rs2]),
			Instruction::Sub { rd, rs1, rs2 } => x[rd] = x[rs1].wrapping_sub(x[rs2]),
			Instruction::Sll { rd, rs1, rs2 } => x[rd] = x[rs1] << (x[rs2] & 0x3F),
			Instruction::Slt { rd, rs1, rs2 } => x[rd] = ((x[rs1] as i64) < (x[rs2] as i64)) as u64,
			Instruction::Sltu { rd, rs1, rs2 } => x[rd] = (x[rs1] < x[rs2]) as u64,
			Instruction::Xor { rd, rs1, rs2 } => x[rd] = x[rs1] ^ x[rs2],
			Instruction::Srl { rd, rs1, rs2 } => x[rd] = x[rs1] >> (x[rs2] & 0x3F),
			Instruction::Sra { rd, rs1, rs2 } => x[rd] = ((x[rs1] as i64) >> (x[rs2] & 0x3F)) as u64,
			Instruction::Or { rd, rs1, rs2 } => x[rd] = x[rs1] | x[rs2],
			Instruction::And { rd, rs1, rs2 } => x[rd] = x[rs1] & x[rs2],

			// ---------- M ----------
			// the MULH ones give the top half of the 128-bit result, the only difference is signed vs unsigned inputs
			// dividing never crashes in RISC-V: x / 0 is all ones, x % 0 is x, and MIN / -1 is handled by wrapping_div/rem
			Instruction::Mul { rd, rs1, rs2 } => x[rd] = x[rs1].wrapping_mul(x[rs2]),
			Instruction::Mulh { rd, rs1, rs2 } => x[rd] = ((x[rs1] as i64 as i128 * x[rs2] as i64 as i128) >> 64) as u64,
			Instruction::Mulhsu { rd, rs1, rs2 } => x[rd] = ((x[rs1] as i64 as i128 * x[rs2] as i128) >> 64) as u64,
			Instruction::Mulhu { rd, rs1, rs2 } => x[rd] = ((x[rs1] as u128 * x[rs2] as u128) >> 64) as u64,
			Instruction::Div { rd, rs1, rs2 } => {
				x[rd] = if x[rs2] == 0 { u64::MAX } else { (x[rs1] as i64).wrapping_div(x[rs2] as i64) as u64 };
			}
			Instruction::Divu { rd, rs1, rs2 } => x[rd] = if x[rs2] == 0 { u64::MAX } else { x[rs1] / x[rs2] },
			Instruction::Rem { rd, rs1, rs2 } => {
				x[rd] = if x[rs2] == 0 { x[rs1] } else { (x[rs1] as i64).wrapping_rem(x[rs2] as i64) as u64 };
			}
			Instruction::Remu { rd, rs1, rs2 } => x[rd] = if x[rs2] == 0 { x[rs1] } else { x[rs1] % x[rs2] },

			// ---------- I-type arithmetic ----------
			Instruction::Addi { rd, rs1, imm } => x[rd] = x[rs1].wrapping_add(imm as u64),
			Instruction::Slti { rd, rs1, imm } => x[rd] = ((x[rs1] as i64) < imm) as u64,
			Instruction::Sltiu { rd, rs1, imm } => x[rd] = (x[rs1] < imm as u64) as u64,
			Instruction::Xori { rd, rs1, imm } => x[rd] = x[rs1] ^ (imm as u64),
			Instruction::Ori { rd, rs1, imm } => x[rd] = x[rs1] | (imm as u64),
			Instruction::Andi { rd, rs1, imm } => x[rd] = x[rs1] & (imm as u64),
			Instruction::Slli { rd, rs1, shamt } => x[rd] = x[rs1] << shamt,
			Instruction::Srli { rd, rs1, shamt } => x[rd] = x[rs1] >> shamt,
			Instruction::Srai { rd, rs1, shamt } => x[rd] = ((x[rs1] as i64) >> shamt) as u64,

			// ---------- Loads ----------
			// signed loads sign-extend to 64 bits, the "u" versions fill with zeros
			Instruction::Lb { rd, rs1, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				x[rd] = read(mem, addr, 1) as i8 as u64;
			}
			Instruction::Lh { rd, rs1, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				x[rd] = read(mem, addr, 2) as i16 as u64;
			}
			Instruction::Lw { rd, rs1, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				x[rd] = read(mem, addr, 4) as i32 as u64;
			}
			Instruction::Ld { rd, rs1, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				x[rd] = read(mem, addr, 8);
			}
			Instruction::Lbu { rd, rs1, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				x[rd] = read(mem, addr, 1);
			}
			Instruction::Lhu { rd, rs1, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				x[rd] = read(mem, addr, 2);
			}
			Instruction::Lwu { rd, rs1, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				x[rd] = read(mem, addr, 4);
			}

			// ---------- Stores ----------
			// `write` only stores the lowest `size` bytes of the register
			Instruction::Sb { rs1, rs2, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				write(mem, addr, 1, x[rs2]);
			}
			Instruction::Sh { rs1, rs2, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				write(mem, addr, 2, x[rs2]);
			}
			Instruction::Sw { rs1, rs2, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				write(mem, addr, 4, x[rs2]);
			}
			Instruction::Sd { rs1, rs2, imm } => {
				let addr = x[rs1].wrapping_add(imm as u64);
				write(mem, addr, 8, x[rs2]);
			}

			// ---------- Branches ----------
			Instruction::Beq { rs1, rs2, offset } => {
				if x[rs1] == x[rs2] {
					next_pc = cur_pc.wrapping_add(offset as u64);
				}
			}
			Instruction::Bne { rs1, rs2, offset } => {
				if x[rs1] != x[rs2] {
					next_pc = cur_pc.wrapping_add(offset as u64);
				}
			}
			Instruction::Blt { rs1, rs2, offset } => {
				if (x[rs1] as i64) < (x[rs2] as i64) {
					next_pc = cur_pc.wrapping_add(offset as u64);
				}
			}
			Instruction::Bge { rs1, rs2, offset } => {
				if (x[rs1] as i64) >= (x[rs2] as i64) {
					next_pc = cur_pc.wrapping_add(offset as u64);
				}
			}
			Instruction::Bltu { rs1, rs2, offset } => {
				if x[rs1] < x[rs2] {
					next_pc = cur_pc.wrapping_add(offset as u64);
				}
			}
			Instruction::Bgeu { rs1, rs2, offset } => {
				if x[rs1] >= x[rs2] {
					next_pc = cur_pc.wrapping_add(offset as u64);
				}
			}

			// ---------- Jumps ----------
			Instruction::Jal { rd, offset } => {
				x[rd] = cur_pc.wrapping_add(len);
				next_pc = cur_pc.wrapping_add(offset as u64);
			}
			Instruction::Jalr { rd, rs1, imm } => {
				// compute the target BEFORE writing rd, because rd and rs1 can be the same register
				let target = x[rs1].wrapping_add(imm as u64) & !1;
				x[rd] = cur_pc.wrapping_add(len);
				next_pc = target;
			}

			// ---------- Upper immediates ----------
			Instruction::Lui { rd, imm } => x[rd] = imm as u64,
			Instruction::Auipc { rd, imm } => x[rd] = cur_pc.wrapping_add(imm as u64),

			// ---------- RV64: 32-bit math ----------
			// cut the inputs to 32 bits, do the math, then sign-extend the result
			Instruction::Addiw { rd, rs1, imm } => x[rd] = (x[rs1] as u32).wrapping_add(imm as u32) as i32 as u64,
			Instruction::Slliw { rd, rs1, shamt } => x[rd] = ((x[rs1] as u32) << shamt) as i32 as u64,
			Instruction::Srliw { rd, rs1, shamt } => x[rd] = ((x[rs1] as u32) >> shamt) as i32 as u64,
			Instruction::Sraiw { rd, rs1, shamt } => x[rd] = ((x[rs1] as i32) >> shamt) as u64,
			Instruction::Addw { rd, rs1, rs2 } => x[rd] = (x[rs1] as u32).wrapping_add(x[rs2] as u32) as i32 as u64,
			Instruction::Subw { rd, rs1, rs2 } => x[rd] = (x[rs1] as u32).wrapping_sub(x[rs2] as u32) as i32 as u64,
			Instruction::Sllw { rd, rs1, rs2 } => x[rd] = ((x[rs1] as u32) << (x[rs2] & 0x1F)) as i32 as u64,
			Instruction::Srlw { rd, rs1, rs2 } => x[rd] = ((x[rs1] as u32) >> (x[rs2] & 0x1F)) as i32 as u64,
			Instruction::Sraw { rd, rs1, rs2 } => x[rd] = ((x[rs1] as i32) >> (x[rs2] & 0x1F)) as u64,

			// ---------- M, 32-bit (divuw/remuw get sign-extended) ----------
			Instruction::Mulw { rd, rs1, rs2 } => x[rd] = (x[rs1] as i32).wrapping_mul(x[rs2] as i32) as u64,
			Instruction::Divw { rd, rs1, rs2 } => {
				x[rd] = if x[rs2] as i32 == 0 { u64::MAX } else { (x[rs1] as i32).wrapping_div(x[rs2] as i32) as u64 };
			}
			Instruction::Divuw { rd, rs1, rs2 } => {
				x[rd] = if x[rs2] as u32 == 0 { u64::MAX } else { ((x[rs1] as u32) / (x[rs2] as u32)) as i32 as u64 };
			}
			Instruction::Remw { rd, rs1, rs2 } => {
				x[rd] = if x[rs2] as i32 == 0 { x[rs1] as i32 as u64 } else { (x[rs1] as i32).wrapping_rem(x[rs2] as i32) as u64 };
			}
			Instruction::Remuw { rd, rs1, rs2 } => {
				x[rd] = if x[rs2] as u32 == 0 { x[rs1] as i32 as u64 } else { ((x[rs1] as u32) % (x[rs2] as u32)) as i32 as u64 };
			}

			// ---------- A ----------
			// we only have one core, so an atomic is just read, change, write back.
			// lr remembers the address, sc only writes if it's still the same one (rd = 0 if it worked, 1 if not)
			Instruction::Lr { rd, rs1, size } => {
				let addr = aligned(x[rs1], size);
				x[rd] = amo_extend(read(mem, addr, size), size);
				*reservation = Some(addr);
			}
			Instruction::Sc { rd, rs1, rs2, size } => {
				let addr = aligned(x[rs1], size);
				let ok = *reservation == Some(addr);
				if ok {
					write(mem, addr, size, x[rs2]);
				}
				x[rd] = !ok as u64;
				*reservation = None;
			}
			Instruction::Amo { rd, rs1, rs2, size, op } => {
				let addr = aligned(x[rs1], size);
				let old = amo_extend(read(mem, addr, size), size);
				let src = amo_extend(x[rs2], size);
				let new = match op {
					AmoOp::Swap => src,
					AmoOp::Add => old.wrapping_add(src),
					AmoOp::Xor => old ^ src,
					AmoOp::And => old & src,
					AmoOp::Or => old | src,
					AmoOp::Min => (old as i64).min(src as i64) as u64,
					AmoOp::Max => (old as i64).max(src as i64) as u64,
					AmoOp::Minu => old.min(src),
					AmoOp::Maxu => old.max(src),
				};
				write(mem, addr, size, new);
				x[rd] = old;
			}
			// ---------- Csr ----------
			// https://docs.riscv.org/reference/isa/v20260120/unpriv/zicsr.html#csrsideeffects
			Instruction::Csrrw { rd, csr, rs1 } => {
				let old = if rd == 0 { 0 } else {
					read_csr(csrs, *privilege, csr)
				};
				write_csr(csrs, *privilege, csr, x[rs1]);
				if rd != 0 { x[rd] = old }
			},
			Instruction::Csrrs { rd, csr, rs1 } => {
				let old = read_csr(csrs, *privilege, csr);
				if rs1 != 0 {
					write_csr(csrs, *privilege, csr, old | x[rs1])
				}
				x[rd] = old
			},
			Instruction::Csrrc { rd, csr, rs1 } => {
				let old = read_csr(csrs, *privilege, csr);
				if rs1 != 0 {
					write_csr(csrs, *privilege, csr, old & !x[rs1])
				}
				x[rd] = old
			},
			Instruction::Csrrwi { rd, csr, uimm } => {
				let old = if rd == 0 { 0 } else {
					read_csr(csrs, *privilege, csr)
				};
				write_csr(csrs, *privilege, csr, uimm as u64);
				if rd != 0 { x[rd] = old }
			},
			Instruction::Csrrsi { rd, csr, uimm } => {
				let old = read_csr(csrs, *privilege, csr);
				if uimm != 0 {
					write_csr(csrs, *privilege, csr, old | (uimm as u64))
				}
				x[rd] = old
			},
			Instruction::Csrrci { rd, csr, uimm } => {
				let old = read_csr(csrs, *privilege, csr);
				if uimm != 0 {
					write_csr(csrs, *privilege, csr, old & !(uimm as u64))
				}
				x[rd] = old
			},

			// ---------- System ----------
			Instruction::Ecall => halt = true,
			Instruction::Ebreak => {
				println!(concat!(
					"Debugger\n",
					 "q -- quit\n",
					 "<len> @ <addr> -- print <len> bytes at address <addr>\n",
					 "<reg> -- print register of name <reg> (including pc)"
				));
				loop {
					eprint!("> ");
					let mut str = String::new();
					if io::stdin().read_line(&mut str).is_err() {
						break;
					}
					let words: Vec<&str> = str.split_whitespace().collect();
					match words.as_slice() {
						&[s_len, "@", s_addr] => {
							let len = s_len.parse::<usize>();
							let addr = s_addr.parse::<usize>();
							match (len, addr) {
								(Ok(L), Ok(A)) => println!("{:?}", &mem[A..A + L]),
								_ => println!("bad range."),
							}
						}
						&["q"] => break,
						&[reg] => match asm::str2reg(&reg.to_string()) {
							Some(n) => println!("{} = {}", n, x[n as usize]),
							_ => eprintln!("bad register."),
						},
						&[] => {}
						_ => eprintln!("bad command."),
					}
				}
			}
			Instruction::Fence => {} // nothing to do in a simple single-core emulator

			Instruction::Illegal(raw) => {
				panic!("illegal instruction {:#010x} at pc {:#x}", raw, cur_pc);
			}
		}

		x[0] = 0; // x0 is always zero, even if an instruction wrote to it
		*pc = next_pc;
		halt
	}
}

