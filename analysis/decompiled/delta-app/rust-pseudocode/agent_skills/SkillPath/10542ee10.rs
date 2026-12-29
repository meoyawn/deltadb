// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::SkillPath>::sort_key
// Address: 0x10542ee10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCswNYa5su7Pa_12agent_skillsNtB2_9SkillPath8sort_key(mut a0: *mut u64, mut a1: *mut i64) // return-dupe x2
{
  let mut v1: *mut u64; // stack - 0x60 | x1 | x8
  let mut v2: u64; // d0 | stack - 0x78
  let mut v3: i64; // stack - 0x88 | x8
  let mut v4: u8; // stack - 0x41
  let mut v5: *mut (); // x0 | x22
  let mut v6: u64; // x23
  let mut v7: i64; // stack - 0x80 | x9
  let mut v8: u64; // q0 | stack - 0x70
  let mut v9: u64; // stack - 0x68 | x8
  let mut v10: *mut (); // stack - 0x58 | x21
  let mut v11: u64; // stack - 0x50 | x20
  
  if *a1 == 1 {
    __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&mut v1,a1[2],a1[3],0);
    if 0 <= (v11 as i64) { // branch-flip
      if v11 == 0 {
        *a0 = 0;
        a0[1] = 1;
        a0[2] = 0;
        if (v1 as i64) <= 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v1,1); // return-dupe
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = 1;
      v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,1) as *mut ();
      if v5 != core::ptr::null_mut__ {
        memcpy(v5,v10,v11);
        *a0 = v11;
        a0[1] = v5 as u64;
        a0[2] = v11;
        if (v1 as i64) <= 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v1,1);
        return;
      }
    }
    else {
      v6 = 0;
    }
    a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v6,v11) as *mut i64;
  }
  v3 = a1[2];
  v7 = a1[3];
  v2 = 0;
  v8 = 1;
  v11 = 0x60000020;
  v1 = &mut v2;
  v9 = 0;
  v10 = 0x1098b9fb0 as *mut ();
  if __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v3,&mut v1) == 0 {
    *a0 = v2;
    a0[1] = v8;
    a0[2] = v9;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b9c7,0x37,&mut v4,0x1098b9f00,0x1098b9fe0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
