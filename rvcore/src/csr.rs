use crate::csr_error::CsrError;

// to boot xv6 just this is needed 0x300-0x3FF, 0x700-0x7FF, 0xB00-0xBFF
#[derive(Debug, Default)]
pub struct Csr {
    pub mstatus: u32,
    pub mtvec: u32,
    pub mepc: u32,
    pub mcause: u32,
    pub mtval: u32,
}

impl Csr {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn read(&self, _addr: u16) -> Result<u32, CsrError> {
        todo!()
    }
    pub fn write(&mut self, _addr: u16, _value: u32) -> Result<(), CsrError> {
        todo!()
    }
}
// Zicsr (Control and Status Register Extension)
pub fn csrrw(_hart: &mut crate::hart::Hart, _rd: usize, _rs1: usize, _csr: u32) {
    todo!()
}
pub fn csrrs(_hart: &mut crate::hart::Hart, _rd: usize, _rs1: usize, _csr: u32) {
    todo!()
}
pub fn csrrc(_hart: &mut crate::hart::Hart, _rd: usize, _rs1: usize, _csr: u32) {
    todo!()
}
pub fn csrwi(_hart: &mut crate::hart::Hart, _rd: usize, _imm: u32, _csr: u32) {
    todo!()
}
pub fn csrsi(_hart: &mut crate::hart::Hart, _rd: usize, _imm: u32, _csr: u32) {
    todo!()
}
pub fn csrci(_hart: &mut crate::hart::Hart, _rd: usize, _imm: u32, _csr: u32) {
    todo!()
}
