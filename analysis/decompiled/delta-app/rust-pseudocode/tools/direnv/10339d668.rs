// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::direnv::find_applicable_envrc
// Address: 0x10339d668; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools6direnv21find_applicable_envrc(mut a0: *mut i64, mut a1: i64, mut a2: u64)
{
  let mut v1: i64; // stack - 0x60 | x23
  let mut v2: i64; // stack - 0x68 | x1
  let mut v3: [u8; 16]; // x1:x0
  let mut v4: i64; // d0 | stack - 0x60 | stack - 0x80 | x23
  let mut v5: i64; // q0 | stack - 0x58 | stack - 0x78 | x1
  
  loop {
    v3 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(a1,a2);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v2,a1,a2,0x107e8f14a,6);
    v1 = v4;
    if __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path7is_file(v4,v5) & 1 != 0 { // branch-flip
      if v2 != -1 {
        a0[1] = v4;
        a0[2] = v5;
        /* kuna: unstructured goto to label_10339d720 */ panic!("kuna: unstructured goto to label_10339d720");
      }
    }
    else if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v2,1);
    }
    a2 = SUB168(v3,8);
    a1 = SUB168(v3,0);
    if !(SUB168(v3,0) != 0) {
      break;
    }
  }
  v2 = -1;
// label_10339d720:
  *a0 = v2;
  return;
}
