// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::role_avatar::LineAuthors>::new
// Address: 0x10396200c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs5yj3heXl1W2_12delta_common11role_avatarNtB5_11LineAuthors3new(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut u64, mut a3: *mut (), mut a4: u64)
{
  let mut v1: *mut (); // x0 | x23
  let mut v2: u64; // q0 | x8
  let mut v3: u64; // d1 | q0
  let mut v4: u64; // d1 | q1
  let mut v5: u64; // d2 | q1
  let mut v6: u64; // q2
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1420,8) as *mut ();
  if v1 != core::ptr::null_mut__ {
    memcpy(v1,a3,0x1420);
    v3 = *a1;
    v4 = a1[1];
    v2 = a1[3];
    a0[7] = a1[2];
    a0[8] = v2;
    v2 = a1[5];
    v5 = a1[6];
    v6 = a1[7];
    a0[9] = a1[4];
    a0[10] = v2;
    a0[0xb] = v5;
    a0[0xc] = v6;
    v2 = a1[8];
    a0[5] = v3;
    a0[6] = v4;
    v3 = a2[1];
    v4 = a2[2];
    v5 = a2[3];
    *a0 = *a2;
    a0[1] = v3;
    a0[2] = v4;
    a0[3] = v5;
    a0[4] = v1 as u64;
    a0[0xd] = v2;
    a0[0xe] = 0;
    a0[0xf] = a4;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1420); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
