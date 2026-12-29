// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_profiles::profile_file::validate_length
// Address: 0x104ae5478; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file15validate_length(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64)
{
  let mut v1: *mut (); // x0 | x20
  let mut v2: *mut u64; // x8
  let mut v3: u64; // x22
  
  if a5 < a4 {
    if 0 <= (a2 as i64) { // branch-flip
      if a2 == 0 {
        v1 = 0x1 as *mut ();
// label_104ae5510:
        *a0 = a2;
        a0[1] = v1 as u64;
        a0[2] = a2;
        a0[3] = a5;
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = 1;
      v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
      if v1 != core::ptr::null_mut__ {
        memcpy(v1,a1,a2);
        /* kuna: unstructured goto to label_104ae5510 */ panic!("kuna: unstructured goto to label_104ae5510");
      }
    }
    else {
      v3 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2);
    a0 = v2;
  }
  *a0 = 0xffffffffffffffff;
  return;
}
