// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x000000010001a468; symbol: delta::validate_worktree_result

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta24validate_worktree_result(mut a0: *mut struct_0, mut a1: u64, mut a2: i64) -> u64 // return-dupe x5
{
  match a1 { // branch-flip
    4 => {
      if (*a0).field_0x0 == 0x7473696c && a2 == -0x7fffffffffffffff {
        return 0;
      }
    }
    5 => {
      if (*a0).field_0x0 != 0x6e756f6d || *(&mut (*a0).field_0x4 as *mut u8) != b't' { // branch-flip
        if ((*a0).field_0x0 == 0x6772656d && *(&mut (*a0).field_0x4 as *mut u8) == b'e' && (0 <= a2)) {
          return 0;
        }
      }
      else if a2 == -0x7ffffffffffffffe {
        return 0;
      }
    }
    6 => {
      if (*a0).field_0x0 != 0x61657263 || (*a0).field_0x4 != 0x6574 { // branch-flip
        if ((*a0).field_0x0 == 0x61747461 && (*a0).field_0x4 == 0x6863) && a2 == -0x7ffffffffffffffe {
          return 0;
        }
      }
      else if a2 == -0x8000000000000000 {
        return 0;
      }
    }
    7 => {
      if ((*a0).field_0x0 == 0x6f6d6e75 && *((&mut (*a0).field_0x0 as i64 + 3) as *mut i32) == 0x746e756f) && a2 == -0x7ffffffffffffffd {
        return 0;
      }
    }
    _ => {}
    
  }
  return __RNvCs40CL2fjZNU_5delta17unexpected_result(_worktreecontractkeywordsquestionKEYWORDSQUESTIONMESSAGESREVISIONLOGIN_IDdatabaseDATABASEcode_r_,8); // tail-call
}
