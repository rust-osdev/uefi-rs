// SPDX-License-Identifier: MIT OR Apache-2.0

//! Debugger support protocols (UEFI spec chapter 18).

use crate::{Guid, Status, guid, newtype_enum};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

newtype_enum! {
    /// Processor architecture of a [`DebugSupportProtocol`] instance.
    ///
    /// The values are the PE/COFF machine types (`IMAGE_FILE_MACHINE_*`).
    pub enum InstructionSetArchitecture: i32 => {
        IA32 = 0x014c,
        X64 = 0x8664,
        /// Itanium processor family.
        IPF = 0x0200,
        /// EFI byte code.
        EBC = 0x0ebc,
        ARM = 0x01c2,
        AARCH64 = 0xaa64,
        RISCV32 = 0x5032,
        RISCV64 = 0x5064,
        RISCV128 = 0x5128,
        LOONGARCH32 = 0x6232,
        LOONGARCH64 = 0x6264,
    }
}

/// Processor exception type (`EFI_EXCEPTION_TYPE`).
///
/// The meaning of a value depends on the [`InstructionSetArchitecture`], so
/// the constants of different architectures share values.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(transparent)]
pub struct ExceptionType(pub isize);

impl ExceptionType {
    // EBC exception types.
    pub const EBC_UNDEFINED: Self = Self(0);
    pub const EBC_DIVIDE_ERROR: Self = Self(1);
    pub const EBC_DEBUG: Self = Self(2);
    pub const EBC_BREAKPOINT: Self = Self(3);
    pub const EBC_OVERFLOW: Self = Self(4);
    /// Opcode out of range.
    pub const EBC_INVALID_OPCODE: Self = Self(5);
    pub const EBC_STACK_FAULT: Self = Self(6);
    pub const EBC_ALIGNMENT_CHECK: Self = Self(7);
    /// Malformed instruction.
    pub const EBC_INSTRUCTION_ENCODING: Self = Self(8);
    /// `BREAK 0` or undefined `BREAK`.
    pub const EBC_BAD_BREAK: Self = Self(9);
    /// To support debug stepping.
    pub const EBC_SINGLE_STEP: Self = Self(10);

    // IA-32 exception types.
    pub const IA32_DIVIDE_ERROR: Self = Self(0);
    pub const IA32_DEBUG: Self = Self(1);
    pub const IA32_NMI: Self = Self(2);
    pub const IA32_BREAKPOINT: Self = Self(3);
    pub const IA32_OVERFLOW: Self = Self(4);
    pub const IA32_BOUND: Self = Self(5);
    pub const IA32_INVALID_OPCODE: Self = Self(6);
    pub const IA32_DOUBLE_FAULT: Self = Self(8);
    pub const IA32_INVALID_TSS: Self = Self(10);
    pub const IA32_SEG_NOT_PRESENT: Self = Self(11);
    pub const IA32_STACK_FAULT: Self = Self(12);
    pub const IA32_GP_FAULT: Self = Self(13);
    pub const IA32_PAGE_FAULT: Self = Self(14);
    pub const IA32_FP_ERROR: Self = Self(16);
    pub const IA32_ALIGNMENT_CHECK: Self = Self(17);
    pub const IA32_MACHINE_CHECK: Self = Self(18);
    pub const IA32_SIMD: Self = Self(19);

    // x64 exception types.
    pub const X64_DIVIDE_ERROR: Self = Self(0);
    pub const X64_DEBUG: Self = Self(1);
    pub const X64_NMI: Self = Self(2);
    pub const X64_BREAKPOINT: Self = Self(3);
    pub const X64_OVERFLOW: Self = Self(4);
    pub const X64_BOUND: Self = Self(5);
    pub const X64_INVALID_OPCODE: Self = Self(6);
    pub const X64_DOUBLE_FAULT: Self = Self(8);
    pub const X64_INVALID_TSS: Self = Self(10);
    pub const X64_SEG_NOT_PRESENT: Self = Self(11);
    pub const X64_STACK_FAULT: Self = Self(12);
    pub const X64_GP_FAULT: Self = Self(13);
    pub const X64_PAGE_FAULT: Self = Self(14);
    pub const X64_FP_ERROR: Self = Self(16);
    pub const X64_ALIGNMENT_CHECK: Self = Self(17);
    pub const X64_MACHINE_CHECK: Self = Self(18);
    pub const X64_SIMD: Self = Self(19);

    // Itanium processor family exception types.
    pub const IPF_VHTP_TRANSLATION: Self = Self(0);
    pub const IPF_INSTRUCTION_TLB: Self = Self(1);
    pub const IPF_DATA_TLB: Self = Self(2);
    pub const IPF_ALT_INSTRUCTION_TLB: Self = Self(3);
    pub const IPF_ALT_DATA_TLB: Self = Self(4);
    pub const IPF_DATA_NESTED_TLB: Self = Self(5);
    pub const IPF_INSTRUCTION_KEY_MISSED: Self = Self(6);
    pub const IPF_DATA_KEY_MISSED: Self = Self(7);
    pub const IPF_DIRTY_BIT: Self = Self(8);
    pub const IPF_INSTRUCTION_ACCESS_BIT: Self = Self(9);
    pub const IPF_DATA_ACCESS_BIT: Self = Self(10);
    pub const IPF_BREAKPOINT: Self = Self(11);
    pub const IPF_EXTERNAL_INTERRUPT: Self = Self(12);
    // 13 - 19 reserved
    pub const IPF_PAGE_NOT_PRESENT: Self = Self(20);
    pub const IPF_KEY_PERMISSION: Self = Self(21);
    pub const IPF_INSTRUCTION_ACCESS_RIGHTS: Self = Self(22);
    pub const IPF_DATA_ACCESS_RIGHTS: Self = Self(23);
    pub const IPF_GENERAL_EXCEPTION: Self = Self(24);
    pub const IPF_DISABLED_FP_REGISTER: Self = Self(25);
    pub const IPF_NAT_CONSUMPTION: Self = Self(26);
    pub const IPF_SPECULATION: Self = Self(27);
    // 28 reserved
    pub const IPF_DEBUG: Self = Self(29);
    pub const IPF_UNALIGNED_REFERENCE: Self = Self(30);
    pub const IPF_UNSUPPORTED_DATA_REFERENCE: Self = Self(31);
    pub const IPF_FP_FAULT: Self = Self(32);
    pub const IPF_FP_TRAP: Self = Self(33);
    pub const IPF_LOWER_PRIVILEGE_TRANSFER_TRAP: Self = Self(34);
    pub const IPF_TAKEN_BRANCH: Self = Self(35);
    pub const IPF_SINGLE_STEP: Self = Self(36);
    // 37 - 44 reserved
    pub const IPF_IA32_EXCEPTION: Self = Self(45);
    pub const IPF_IA32_INTERCEPT: Self = Self(46);
    pub const IPF_IA32_INTERRUPT: Self = Self(47);

    // ARM exception types.
    pub const ARM_RESET: Self = Self(0);
    pub const ARM_UNDEFINED_INSTRUCTION: Self = Self(1);
    pub const ARM_SOFTWARE_INTERRUPT: Self = Self(2);
    pub const ARM_PREFETCH_ABORT: Self = Self(3);
    pub const ARM_DATA_ABORT: Self = Self(4);
    pub const ARM_RESERVED: Self = Self(5);
    pub const ARM_IRQ: Self = Self(6);
    pub const ARM_FIQ: Self = Self(7);
    /// The maximum valid ARM exception type.
    pub const MAX_ARM_EXCEPTION: Self = Self::ARM_FIQ;

    // AArch64 exception types.
    pub const AARCH64_SYNCHRONOUS_EXCEPTIONS: Self = Self(0);
    pub const AARCH64_IRQ: Self = Self(1);
    pub const AARCH64_FIQ: Self = Self(2);
    pub const AARCH64_SERROR: Self = Self(3);
    /// The maximum valid AArch64 exception type.
    pub const MAX_AARCH64_EXCEPTION: Self = Self::AARCH64_SERROR;

    // RISC-V exception types.
    pub const RISCV_INST_MISALIGNED: Self = Self(0);
    pub const RISCV_INST_ACCESS_FAULT: Self = Self(1);
    pub const RISCV_ILLEGAL_INST: Self = Self(2);
    pub const RISCV_BREAKPOINT: Self = Self(3);
    pub const RISCV_LOAD_ADDRESS_MISALIGNED: Self = Self(4);
    pub const RISCV_LOAD_ACCESS_FAULT: Self = Self(5);
    pub const RISCV_STORE_AMO_ADDRESS_MISALIGNED: Self = Self(6);
    pub const RISCV_STORE_AMO_ACCESS_FAULT: Self = Self(7);
    pub const RISCV_ENV_CALL_FROM_UMODE: Self = Self(8);
    pub const RISCV_ENV_CALL_FROM_SMODE: Self = Self(9);
    pub const RISCV_ENV_CALL_FROM_MMODE: Self = Self(11);
    pub const RISCV_INST_PAGE_FAULT: Self = Self(12);
    pub const RISCV_LOAD_PAGE_FAULT: Self = Self(13);
    pub const RISCV_STORE_AMO_PAGE_FAULT: Self = Self(15);

    // RISC-V interrupt types. As in the `scause` CSR, the most significant
    // bit marks an interrupt and the remaining bits hold the interrupt
    // number. This follows EDK2: the spec's interrupt values (1 to 11) lack
    // that bit and collide with the exception types above.
    pub const RISCV_IRQ_SOFT_FROM_SMODE: Self = Self(isize::MIN | 1);
    pub const RISCV_IRQ_SOFT_FROM_VSMODE: Self = Self(isize::MIN | 2);
    pub const RISCV_IRQ_SOFT_FROM_MMODE: Self = Self(isize::MIN | 3);
    pub const RISCV_IRQ_TIMER_FROM_SMODE: Self = Self(isize::MIN | 5);

    // LoongArch exception types. They are the `Ecode` field of the `ESTAT`
    // CSR (bits 16 to 21).
    pub const LOONGARCH_INT: Self = Self(0);
    pub const LOONGARCH_PIL: Self = Self(1);
    pub const LOONGARCH_PIS: Self = Self(2);
    pub const LOONGARCH_PIF: Self = Self(3);
    pub const LOONGARCH_PME: Self = Self(4);
    pub const LOONGARCH_PNR: Self = Self(5);
    pub const LOONGARCH_PNX: Self = Self(6);
    pub const LOONGARCH_PPI: Self = Self(7);
    pub const LOONGARCH_ADE: Self = Self(8);
    pub const LOONGARCH_ALE: Self = Self(9);
    pub const LOONGARCH_BCE: Self = Self(10);
    pub const LOONGARCH_SYS: Self = Self(11);
    pub const LOONGARCH_BRK: Self = Self(12);
    pub const LOONGARCH_INE: Self = Self(13);
    pub const LOONGARCH_IPE: Self = Self(14);
    pub const LOONGARCH_FPD: Self = Self(15);
    pub const LOONGARCH_SXD: Self = Self(16);
    pub const LOONGARCH_ASXD: Self = Self(17);
    pub const LOONGARCH_FPE: Self = Self(18);
    pub const LOONGARCH_WPE: Self = Self(19);
    pub const LOONGARCH_BTD: Self = Self(20);
    pub const LOONGARCH_BTE: Self = Self(21);
    pub const LOONGARCH_GSPR: Self = Self(22);
    pub const LOONGARCH_HVC: Self = Self(23);
    pub const LOONGARCH_GCXC: Self = Self(24);
    /// The maximum valid LoongArch exception type.
    pub const MAX_LOONGARCH_EXCEPTION: Self = Self(64);

    // LoongArch interrupt types.
    pub const LOONGARCH_INT_SIP0: Self = Self(0);
    pub const LOONGARCH_INT_SIP1: Self = Self(1);
    pub const LOONGARCH_INT_IP0: Self = Self(2);
    pub const LOONGARCH_INT_IP1: Self = Self(3);
    pub const LOONGARCH_INT_IP2: Self = Self(4);
    pub const LOONGARCH_INT_IP3: Self = Self(5);
    pub const LOONGARCH_INT_IP4: Self = Self(6);
    pub const LOONGARCH_INT_IP5: Self = Self(7);
    pub const LOONGARCH_INT_IP6: Self = Self(8);
    pub const LOONGARCH_INT_IP7: Self = Self(9);
    pub const LOONGARCH_INT_PMC: Self = Self(10);
    pub const LOONGARCH_INT_TIMER: Self = Self(11);
    pub const LOONGARCH_INT_IPI: Self = Self(12);
    /// The maximum valid LoongArch interrupt type.
    pub const MAX_LOONGARCH_INTERRUPT: Self = Self(16);
}

/// Callback that the debug agent registers with
/// [`DebugSupportProtocol::register_periodic_callback`].
pub type PeriodicCallbackFn = unsafe extern "efiapi" fn(system_context: SystemContext);

/// Callback that the debug agent registers with
/// [`DebugSupportProtocol::register_exception_callback`].
pub type ExceptionCallbackFn =
    unsafe extern "efiapi" fn(exception_type: ExceptionType, system_context: SystemContext);

/// Debug Support protocol (`EFI_DEBUG_SUPPORT_PROTOCOL`, spec 18.2).
///
/// Used by a debug agent to register callbacks that are invoked periodically
/// or on processor exceptions.
#[derive(Debug)]
#[repr(C)]
pub struct DebugSupportProtocol {
    pub isa: InstructionSetArchitecture,

    pub get_maximum_processor_index:
        unsafe extern "efiapi" fn(this: *const Self, max_processor_index: *mut usize) -> Status,

    /// Passing `None` as `periodic_callback` unregisters the callback.
    pub register_periodic_callback: unsafe extern "efiapi" fn(
        this: *mut Self,
        processor_index: usize,
        periodic_callback: Option<PeriodicCallbackFn>,
    ) -> Status,

    /// Passing `None` as `exception_callback` unregisters the callback.
    pub register_exception_callback: unsafe extern "efiapi" fn(
        this: *mut Self,
        processor_index: usize,
        exception_callback: Option<ExceptionCallbackFn>,
        exception_type: ExceptionType,
    ) -> Status,

    pub invalidate_instruction_cache: unsafe extern "efiapi" fn(
        this: *mut Self,
        processor_index: usize,
        start: *const c_void,
        length: u64,
    ) -> Status,
}

impl DebugSupportProtocol {
    pub const GUID: Guid = guid!("2755590c-6f3c-42fa-9ea4-a3ba543cda25");
}

/// Processor context passed to [`PeriodicCallbackFn`] and
/// [`ExceptionCallbackFn`].
///
/// The active field depends on the [`InstructionSetArchitecture`] of the
/// [`DebugSupportProtocol`] instance. The debug agent may modify the context,
/// which is then restored when the callback returns.
///
/// The spec also lists RISC-V 32 and RISC-V 128 contexts. They are omitted
/// because EDK2 does not define them.
#[derive(Clone, Copy)]
#[repr(C)]
pub union SystemContext {
    pub system_context_ebc: *mut SystemContextEbc,
    pub system_context_ia32: *mut SystemContextIa32,
    pub system_context_x64: *mut SystemContextX64,
    pub system_context_ipf: *mut SystemContextIpf,
    pub system_context_arm: *mut SystemContextArm,
    pub system_context_aarch64: *mut SystemContextAArch64,
    pub system_context_riscv64: *mut SystemContextRiscV64,
    pub system_context_loongarch64: *mut SystemContextLoongArch64,
}

impl Debug for SystemContext {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("SystemContext").finish()
    }
}

/// System context of the EFI byte code virtual machine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SystemContextEbc {
    pub r0: u64,
    pub r1: u64,
    pub r2: u64,
    pub r3: u64,
    pub r4: u64,
    pub r5: u64,
    pub r6: u64,
    pub r7: u64,
    pub flags: u64,
    pub control_flags: u64,
    pub ip: u64,
}
const _: () = assert!(size_of::<SystemContextEbc>() == 88);

/// FXSAVE state (FP, MMX, and XMM registers) of IA-32 processors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct FxSaveStateIa32 {
    pub fcw: u16,
    pub fsw: u16,
    pub ftw: u16,
    pub opcode: u16,
    pub eip: u32,
    pub cs: u16,
    pub reserved1: u16,
    pub data_offset: u32,
    pub ds: u16,
    pub reserved2: [u8; 10],
    pub st0_mm0: [u8; 10],
    pub reserved3: [u8; 6],
    pub st1_mm1: [u8; 10],
    pub reserved4: [u8; 6],
    pub st2_mm2: [u8; 10],
    pub reserved5: [u8; 6],
    pub st3_mm3: [u8; 10],
    pub reserved6: [u8; 6],
    pub st4_mm4: [u8; 10],
    pub reserved7: [u8; 6],
    pub st5_mm5: [u8; 10],
    pub reserved8: [u8; 6],
    pub st6_mm6: [u8; 10],
    pub reserved9: [u8; 6],
    pub st7_mm7: [u8; 10],
    pub reserved10: [u8; 6],
    pub xmm0: [u8; 16],
    pub xmm1: [u8; 16],
    pub xmm2: [u8; 16],
    pub xmm3: [u8; 16],
    pub xmm4: [u8; 16],
    pub xmm5: [u8; 16],
    pub xmm6: [u8; 16],
    pub xmm7: [u8; 16],
    pub reserved11: [u8; 14 * 16],
}
const _: () = assert!(size_of::<FxSaveStateIa32>() == 512);

/// System context of IA-32 processors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SystemContextIa32 {
    /// Additional data pushed on the stack by some types of IA-32
    /// exceptions.
    pub exception_data: u32,
    pub fx_save_state: FxSaveStateIa32,
    pub dr0: u32,
    pub dr1: u32,
    pub dr2: u32,
    pub dr3: u32,
    pub dr6: u32,
    pub dr7: u32,
    pub cr0: u32,
    /// Reserved.
    pub cr1: u32,
    pub cr2: u32,
    pub cr3: u32,
    pub cr4: u32,
    pub eflags: u32,
    pub ldtr: u32,
    pub tr: u32,
    pub gdtr: [u32; 2],
    pub idtr: [u32; 2],
    pub eip: u32,
    pub gs: u32,
    pub fs: u32,
    pub es: u32,
    pub ds: u32,
    pub cs: u32,
    pub ss: u32,
    pub edi: u32,
    pub esi: u32,
    pub ebp: u32,
    pub esp: u32,
    pub ebx: u32,
    pub edx: u32,
    pub ecx: u32,
    pub eax: u32,
}
const _: () = assert!(size_of::<SystemContextIa32>() == 648);

/// FXSAVE state (FP, MMX, and XMM registers) of x64 processors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct FxSaveStateX64 {
    pub fcw: u16,
    pub fsw: u16,
    pub ftw: u16,
    pub opcode: u16,
    pub rip: u64,
    pub data_offset: u64,
    pub reserved1: [u8; 8],
    pub st0_mm0: [u8; 10],
    pub reserved2: [u8; 6],
    pub st1_mm1: [u8; 10],
    pub reserved3: [u8; 6],
    pub st2_mm2: [u8; 10],
    pub reserved4: [u8; 6],
    pub st3_mm3: [u8; 10],
    pub reserved5: [u8; 6],
    pub st4_mm4: [u8; 10],
    pub reserved6: [u8; 6],
    pub st5_mm5: [u8; 10],
    pub reserved7: [u8; 6],
    pub st6_mm6: [u8; 10],
    pub reserved8: [u8; 6],
    pub st7_mm7: [u8; 10],
    pub reserved9: [u8; 6],
    pub xmm0: [u8; 16],
    pub xmm1: [u8; 16],
    pub xmm2: [u8; 16],
    pub xmm3: [u8; 16],
    pub xmm4: [u8; 16],
    pub xmm5: [u8; 16],
    pub xmm6: [u8; 16],
    pub xmm7: [u8; 16],
    pub reserved11: [u8; 14 * 16],
}
const _: () = assert!(size_of::<FxSaveStateX64>() == 512);

/// System context of x64 processors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SystemContextX64 {
    /// Additional data pushed on the stack by some types of x64 64-bit mode
    /// exceptions.
    pub exception_data: u64,
    pub fx_save_state: FxSaveStateX64,
    pub dr0: u64,
    pub dr1: u64,
    pub dr2: u64,
    pub dr3: u64,
    pub dr6: u64,
    pub dr7: u64,
    pub cr0: u64,
    /// Reserved.
    pub cr1: u64,
    pub cr2: u64,
    pub cr3: u64,
    pub cr4: u64,
    pub cr8: u64,
    pub rflags: u64,
    pub ldtr: u64,
    pub tr: u64,
    pub gdtr: [u64; 2],
    pub idtr: [u64; 2],
    pub rip: u64,
    pub gs: u64,
    pub fs: u64,
    pub es: u64,
    pub ds: u64,
    pub cs: u64,
    pub ss: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rbp: u64,
    pub rsp: u64,
    pub rbx: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rax: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
}
const _: () = assert!(size_of::<SystemContextX64>() == 856);

/// System context of Itanium processors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SystemContextIpf {
    /// Keeps the bits in `ar_unat` aligned and `f2` 16-byte aligned.
    pub reserved: u64,
    pub r1: u64,
    pub r2: u64,
    pub r3: u64,
    pub r4: u64,
    pub r5: u64,
    pub r6: u64,
    pub r7: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub r16: u64,
    pub r17: u64,
    pub r18: u64,
    pub r19: u64,
    pub r20: u64,
    pub r21: u64,
    pub r22: u64,
    pub r23: u64,
    pub r24: u64,
    pub r25: u64,
    pub r26: u64,
    pub r27: u64,
    pub r28: u64,
    pub r29: u64,
    pub r30: u64,
    pub r31: u64,
    pub f2: [u64; 2],
    pub f3: [u64; 2],
    pub f4: [u64; 2],
    pub f5: [u64; 2],
    pub f6: [u64; 2],
    pub f7: [u64; 2],
    pub f8: [u64; 2],
    pub f9: [u64; 2],
    pub f10: [u64; 2],
    pub f11: [u64; 2],
    pub f12: [u64; 2],
    pub f13: [u64; 2],
    pub f14: [u64; 2],
    pub f15: [u64; 2],
    pub f16: [u64; 2],
    pub f17: [u64; 2],
    pub f18: [u64; 2],
    pub f19: [u64; 2],
    pub f20: [u64; 2],
    pub f21: [u64; 2],
    pub f22: [u64; 2],
    pub f23: [u64; 2],
    pub f24: [u64; 2],
    pub f25: [u64; 2],
    pub f26: [u64; 2],
    pub f27: [u64; 2],
    pub f28: [u64; 2],
    pub f29: [u64; 2],
    pub f30: [u64; 2],
    pub f31: [u64; 2],
    pub pr: u64,
    pub b0: u64,
    pub b1: u64,
    pub b2: u64,
    pub b3: u64,
    pub b4: u64,
    pub b5: u64,
    pub b6: u64,
    pub b7: u64,
    // Application registers.
    pub ar_rsc: u64,
    pub ar_bsp: u64,
    pub ar_bspstore: u64,
    pub ar_rnat: u64,
    pub ar_fcr: u64,
    pub ar_eflag: u64,
    pub ar_csd: u64,
    pub ar_ssd: u64,
    pub ar_cflg: u64,
    pub ar_fsr: u64,
    pub ar_fir: u64,
    pub ar_fdr: u64,
    pub ar_ccv: u64,
    pub ar_unat: u64,
    pub ar_fpsr: u64,
    pub ar_pfs: u64,
    pub ar_lc: u64,
    pub ar_ec: u64,
    // Control registers.
    pub cr_dcr: u64,
    pub cr_itm: u64,
    pub cr_iva: u64,
    pub cr_pta: u64,
    pub cr_ipsr: u64,
    pub cr_isr: u64,
    pub cr_iip: u64,
    pub cr_ifa: u64,
    pub cr_itir: u64,
    pub cr_iipa: u64,
    pub cr_ifs: u64,
    pub cr_iim: u64,
    pub cr_iha: u64,
    // Debug registers.
    pub dbr0: u64,
    pub dbr1: u64,
    pub dbr2: u64,
    pub dbr3: u64,
    pub dbr4: u64,
    pub dbr5: u64,
    pub dbr6: u64,
    pub dbr7: u64,
    pub ibr0: u64,
    pub ibr1: u64,
    pub ibr2: u64,
    pub ibr3: u64,
    pub ibr4: u64,
    pub ibr5: u64,
    pub ibr6: u64,
    pub ibr7: u64,
    /// NaT bits for `r1` to `r31`.
    pub int_nat: u64,
}
const _: () = assert!(size_of::<SystemContextIpf>() == 1192);

/// System context of ARM processors.
///
/// The spec omits `ifar`, but EDK2 defines it and its ARM exception handler
/// fills it in, so this follows EDK2.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SystemContextArm {
    pub r0: u32,
    pub r1: u32,
    pub r2: u32,
    pub r3: u32,
    pub r4: u32,
    pub r5: u32,
    pub r6: u32,
    pub r7: u32,
    pub r8: u32,
    pub r9: u32,
    pub r10: u32,
    pub r11: u32,
    pub r12: u32,
    pub sp: u32,
    pub lr: u32,
    pub pc: u32,
    pub cpsr: u32,
    pub dfsr: u32,
    pub dfar: u32,
    pub ifsr: u32,
    pub ifar: u32,
}
const _: () = assert!(size_of::<SystemContextArm>() == 84);

/// System context of AArch64 processors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SystemContextAArch64 {
    // General purpose registers.
    pub x0: u64,
    pub x1: u64,
    pub x2: u64,
    pub x3: u64,
    pub x4: u64,
    pub x5: u64,
    pub x6: u64,
    pub x7: u64,
    pub x8: u64,
    pub x9: u64,
    pub x10: u64,
    pub x11: u64,
    pub x12: u64,
    pub x13: u64,
    pub x14: u64,
    pub x15: u64,
    pub x16: u64,
    pub x17: u64,
    pub x18: u64,
    pub x19: u64,
    pub x20: u64,
    pub x21: u64,
    pub x22: u64,
    pub x23: u64,
    pub x24: u64,
    pub x25: u64,
    pub x26: u64,
    pub x27: u64,
    pub x28: u64,
    /// `x29`, the frame pointer.
    pub fp: u64,
    /// `x30`, the link register.
    pub lr: u64,
    /// `x31`, the stack pointer.
    pub sp: u64,
    // FP/SIMD registers.
    pub v0: [u64; 2],
    pub v1: [u64; 2],
    pub v2: [u64; 2],
    pub v3: [u64; 2],
    pub v4: [u64; 2],
    pub v5: [u64; 2],
    pub v6: [u64; 2],
    pub v7: [u64; 2],
    pub v8: [u64; 2],
    pub v9: [u64; 2],
    pub v10: [u64; 2],
    pub v11: [u64; 2],
    pub v12: [u64; 2],
    pub v13: [u64; 2],
    pub v14: [u64; 2],
    pub v15: [u64; 2],
    pub v16: [u64; 2],
    pub v17: [u64; 2],
    pub v18: [u64; 2],
    pub v19: [u64; 2],
    pub v20: [u64; 2],
    pub v21: [u64; 2],
    pub v22: [u64; 2],
    pub v23: [u64; 2],
    pub v24: [u64; 2],
    pub v25: [u64; 2],
    pub v26: [u64; 2],
    pub v27: [u64; 2],
    pub v28: [u64; 2],
    pub v29: [u64; 2],
    pub v30: [u64; 2],
    pub v31: [u64; 2],
    /// Exception link register.
    pub elr: u64,
    /// Saved processor status register.
    pub spsr: u64,
    /// Floating point status register.
    pub fpsr: u64,
    /// Exception syndrome register.
    pub esr: u64,
    /// Fault address register.
    pub far: u64,
}
const _: () = assert!(size_of::<SystemContextAArch64>() == 808);

/// System context of RISC-V 64 processors.
///
/// This follows EDK2, whose RISC-V exception handler fills in this layout.
/// The spec instead lists the integer registers by their ABI names, followed
/// by 32 128-bit floating point registers and no CSRs. No known
/// implementation uses that layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SystemContextRiscV64 {
    pub x0: u64,
    pub x1: u64,
    pub x2: u64,
    pub x3: u64,
    pub x4: u64,
    pub x5: u64,
    pub x6: u64,
    pub x7: u64,
    pub x8: u64,
    pub x9: u64,
    pub x10: u64,
    pub x11: u64,
    pub x12: u64,
    pub x13: u64,
    pub x14: u64,
    pub x15: u64,
    pub x16: u64,
    pub x17: u64,
    pub x18: u64,
    pub x19: u64,
    pub x20: u64,
    pub x21: u64,
    pub x22: u64,
    pub x23: u64,
    pub x24: u64,
    pub x25: u64,
    pub x26: u64,
    pub x27: u64,
    pub x28: u64,
    pub x29: u64,
    pub x30: u64,
    pub x31: u64,
    pub sepc: u64,
    pub sstatus: u32,
    pub stval: u32,
}
const _: () = assert!(size_of::<SystemContextRiscV64>() == 272);

/// System context of LoongArch64 processors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SystemContextLoongArch64 {
    pub r0: u64,
    pub r1: u64,
    pub r2: u64,
    pub r3: u64,
    pub r4: u64,
    pub r5: u64,
    pub r6: u64,
    pub r7: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub r16: u64,
    pub r17: u64,
    pub r18: u64,
    pub r19: u64,
    pub r20: u64,
    pub r21: u64,
    pub r22: u64,
    pub r23: u64,
    pub r24: u64,
    pub r25: u64,
    pub r26: u64,
    pub r27: u64,
    pub r28: u64,
    pub r29: u64,
    pub r30: u64,
    pub r31: u64,
    /// Current mode information.
    pub crmd: u64,
    /// Pre-exception mode information.
    pub prmd: u64,
    /// Extended component unit enable.
    pub euen: u64,
    /// Miscellaneous controller.
    pub misc: u64,
    /// Exception configuration.
    pub ecfg: u64,
    /// Exception status.
    pub estat: u64,
    /// Exception return address.
    pub era: u64,
    /// Bad virtual address.
    pub badv: u64,
    /// Bad instruction.
    pub badi: u64,
}
const _: () = assert!(size_of::<SystemContextLoongArch64>() == 328);

/// Debugport protocol (`EFI_DEBUGPORT_PROTOCOL`, spec 18.3).
///
/// Byte stream link between the debug agent and the remote debug host. The
/// functions are called in interrupt context.
#[derive(Debug)]
#[repr(C)]
pub struct DebugPortProtocol {
    pub reset: unsafe extern "efiapi" fn(this: *mut Self) -> Status,

    pub write: unsafe extern "efiapi" fn(
        this: *mut Self,
        timeout: u32,
        buffer_size: *mut usize,
        buffer: *const c_void,
    ) -> Status,

    pub read: unsafe extern "efiapi" fn(
        this: *mut Self,
        timeout: u32,
        buffer_size: *mut usize,
        buffer: *mut c_void,
    ) -> Status,

    pub poll: unsafe extern "efiapi" fn(this: *const Self) -> Status,
}

impl DebugPortProtocol {
    /// Protocol GUID.
    ///
    /// It is also the vendor GUID of the debugport messaging device path node
    /// (spec 18.3.7) and of the `DEBUGPORT` variable (spec 18.3.8).
    pub const GUID: Guid = guid!("eba4e8d2-3858-41ec-a281-2647ba9660d0");
}
