// Kuna v1.906 recovered Rust pseudocode. This is not original or guaranteed compilable Rust.
// Target Mach-O SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Saved worker stream: analysis/full-app/aborted-all-job-snapshot/chunk0.res

// BEGIN 0x104d0d7b8 frame_offset=8787 frame_length=1502 frame_sha256=029c692b1a736e78b2730697e0d9c736259081ace8c363eb38668ce79fee1bbc
// demangled: "_ts_lex"
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn _ts_lex(mut a0: *mut (), mut a1: u16) -> u64
{
  let mut v1: u16; // tmp
  
  (**((a0 as i64 + 0x28) as *mut *mut *const ()))();
  if a1 <= 0x820 {
    v1 = *((a1 as u64 * 2 + 0x108b4c164) as *mut u16);
    return (*((v1 as u64 * 4 + 0x104d0d83c) as *mut *const ()))(); // jump-as-call
  }
  return 0;
}
// END 0x104d0d7b8

// BEGIN 0x104d325b4 frame_offset=10289 frame_length=1502 frame_sha256=2191a266a7bfd8044d308747315613868243e6c8a704d9624510b21d88bfd85d
// demangled: "_ts_lex"
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn _ts_lex(mut a0: *mut (), mut a1: u16) -> u64
{
  let mut v1: u16; // tmp
  
  (**((a0 as i64 + 0x28) as *mut *mut *const ()))();
  if a1 <= 0x8c6 {
    v1 = *((a1 as u64 * 2 + 0x108b83800) as *mut u16);
    return (*((v1 as u64 * 4 + 0x104d32638) as *mut *const ()))(); // jump-as-call
  }
  return 0;
}
// END 0x104d325b4

// BEGIN 0x104bef194 frame_offset=17606 frame_length=3763 frame_sha256=c66bd3a88beb8fb9e1f059b1a01d90e992835bd2a3d89f3ad1fcbe601298aff9
// demangled: "_Io.Writer.printValue__anon_114181"
// _Io.Writer.printValue__anon_114181
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn _Io_Writer_printValue__anon_114181(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: i64; // stack - 0xd0 | x24
  let mut v2: *mut u8; // stack - 0x78 | x1
  let mut v3: u64; // x22
  let mut v4: u64; // stack - 0x70 | x24
  let mut v5: i16; // stack - 0xc8 | w0
  let mut v6: u64; // stack - 0x70 | x24
  
  v3 = 0;
  loop {
    loop {
      v4 = 4 - v3;
      if (a0[2] as u64) < a0[3] + v4 {
        break;
      }
      memcpy((a0[1] + a0[3]) as *mut (),&mut ______[v3],v4);
      a0[3] = a0[3] + v4;
      v3 = v4 + v3;
      if 4 <= v3 {
        /* kuna: unstructured goto to label_104bef2a4 */ panic!("kuna: unstructured goto to label_104bef2a4");
      }
    }
    v2 = &mut ______[v3];
    v6 = v4;
    (**(*a0 as *mut *mut *const ()))(&mut v1,a0,&mut v2,1,1);
    if v5 != 0 {
      return;
    }
    v3 = v1 + v3;
    if !(v3 <= 3) {
      break;
    }
  }
// label_104bef2a4:
  (*((*((*((a1 as i64 + 0x38) as *mut u32) as u64 + 0x1086bc8fe) as *mut u8) as u64 * 4 + 0x104bef2cc) as *mut *const ()))(); // jump-as-call
  return;
}
// END 0x104bef194

// BEGIN 0x103f1e624 frame_offset=21369 frame_length=2918 frame_sha256=606ad1213d4ff3d2782f01f3653b382355a46716b68f028643873ec5b77ff88b
// demangled: "tools_ui::thread_terminal_layout::initial_running_terminals::{closure#0}::{closure#0}"
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNCNCNvNtCs8Xwf1g8Uyxg_8tools_ui22thread_terminal_layout25initial_running_terminals00B7_(mut a0: u64, mut a1: u64, mut a2: *mut u64)
{
  let mut v1: i64; // x8
  let mut v2: [u8; 128]; // stack - 0xe0
  
  v1 = 0xf;
  if 0xf <= *a2 {
    v1 = *a2 - 0xf;
  }
  (*((*((v1 * 2 + 0x1082c43e6) as *mut u16) as u64 * 4 + 0x103f1e6b4) as *mut *const ()))(v2); // jump-as-call
  return;
}
// END 0x103f1e624

