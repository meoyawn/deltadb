// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::Skill>::render
// Address: 0x10542f5d0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CswNYa5su7Pa_12agent_skillsNtB5_5Skill6render(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: *mut *const (); // stack - 0x90 | x20 | x23 | x27
  let mut v2: *mut (); // stack - 0x78 | x22 | x25
  let mut v3: *mut *mut *mut *mut u64; // stack - 0x70 | x24
  let mut v4: *mut *mut *mut *mut u64; // stack - 0x80 | x1 | x22 | x8
  let mut v5: *mut *mut *mut *mut u64; // stack - 0x98 | x1 | x24 | x8
  let mut v6: i64; // d0 | stack - 0xc0 | x8
  let mut v7: *mut *mut *mut *mut u64; // stack - 0xa8
  let mut v8: *mut *mut u64; // stack - 0xd0 | x9
  let mut v9: u8; // stack - 0x61
  let mut v10: u64; // stack - 0x88 | x21 | x25 | x26 | x8 | x9
  let mut v11: *mut *mut *mut *mut u64; // stack - 0x70 | stack - 0x80 | x22 | x23
  let mut v12: i64; // stack - 0xb0 | x22 | x24 | x26
  let mut v13: *mut *mut *mut *mut u64; // stack - 0x70 | x22 | x23
  let mut v14: *mut *mut *mut *mut u64; // stack - 0x98 | x24
  let mut v15: u64; // stack - 0x88 | x26
  let mut v16: u64; // x27
  let mut v17: *mut (); // stack - 0x78 | x0 | x19 | x28
  let mut v18: u64; // stack - 0x90 | stack - 0xd8 | x21
  let mut v19: u64; // stack - 0xc8 | x8
  let mut v20: i64; // q0 | stack - 0xb8 | x8
  let mut v21: i64; // stack - 0xb0 | x22 | x24 | x26 | x28 | x8
  let mut v22: *mut *const (); // stack - 0xa0
  let mut v23: *mut *const (); // stack - 0x90 | x20 | x21 | x23 | x27
  let mut v24: u64; // stack - 0x88 | x21 | x25 | x26
  let mut v25: *mut (); // stack - 0x78 | x22 | x25 | x28
  let mut v26: *mut *mut *mut *mut u64; // stack - 0x70 | x22 | x23 | x24
  
  v10 = *((a1 as i64 + 0x88) as *mut u64) ^ 0x8000000000000000;
  if 0 <= (*((a1 as i64 + 0x88) as *mut u64) as i64) {
    v10 = 2;
  }
  if v10 != 0 { // branch-flip
    if v10 != 1 { // branch-flip
      v5 = core::ptr::null_mut__;
      v23 = 0x1 as *mut *const ();
      v26 = 0x60000020 as *mut *mut *mut *mut u64;
      v4 = &mut v5 as *mut *mut *mut *mut u64;
      v24 = 0;
      v25 = 0x1098b9fb0 as *mut ();
      if __RNvXs0_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeLabelNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1 as i64 + 0xa0,&mut v4) != 0 {
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b9c7,0x37,&mut v9,0x1098b9f00,0x1098b9fe0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v15 = v24;
      v18 = v23;
      v14 = v5;
      __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&mut v4,*((a1 as i64 + 0x90) as *mut u64),*((a1 as i64 + 0x98) as *mut u64),0);
      v11 = v26;
      if 0 <= (v26 as i64) {
        /* kuna: unstructured goto to label_10542f6c0 */ panic!("kuna: unstructured goto to label_10542f6c0");
      }
      v16 = 0;
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v11);
// label_10542f6c0:
        v2 = v25;
        if v11 == core::ptr::null_mut__ {
          v17 = 0x1 as *mut ();
          if (v4 as i64) <= 0 {
            /* kuna: unstructured goto to label_10542f70c */ panic!("kuna: unstructured goto to label_10542f70c");
          }
          /* kuna: unstructured goto to label_10542f700 */ panic!("kuna: unstructured goto to label_10542f700");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = 1;
        v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,1) as *mut ();
        if !(v17 == core::ptr::null_mut__) {
          break;
        }
      }
      memcpy(v17,v2,v11 as u64);
      if 1 <= (v4 as i64) {
// label_10542f700:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v4,1);
      }
// label_10542f70c:
      v8 = 0x10910b9a9 as *mut *mut u64;
      v19 = 7;
      v13 = v11;
    }
    else {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,a1 as i64 + 0x90);
      v14 = 0xffffffffffffffff as *mut *mut *mut *mut u64;
      v8 = 0x10910b9a3 as *mut *mut u64;
      v19 = 6;
      v11 = v4;
      v13 = v26;
      v17 = v25;
    }
  }
  else {
    v11 = 0xffffffffffffffff as *mut *mut *mut *mut u64;
    v19 = 7;
    v14 = 0xffffffffffffffff as *mut *mut *mut *mut u64;
    v8 = 0x10910b99c as *mut *mut u64;
  }
  __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v4,*((a1 as i64 + 0x30) as *mut u64),*((a1 as i64 + 0x38) as *mut u64));
  v23 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v5 = &mut v4 as *mut *mut *mut *mut u64;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v6,0x10940edb4,&mut v5);
  if v4 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
  }
  if v14 != 0xffffffffffffffff as *mut *mut *mut *mut u64 { // branch-flip
    __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v4,v18,v15);
    v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v7 = &mut v4 as *mut *mut *mut *mut u64;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10940edd0,&mut v7);
    if v4 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
    }
    v10 = v24;
    v1 = v23;
    if v24 <= ((v6 - v21) as u64) { // branch-flip
      if v24 != 0 {
        /* kuna: unstructured goto to label_10542f7d0 */ panic!("kuna: unstructured goto to label_10542f7d0");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v21,v24,1,1);
// label_10542f7d0:
      memcpy((v20 + v21) as *mut (),v1,v10);
    }
    v12 = v21 + v10;
    v21 = v12;
    if v5 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
    }
    if v14 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v14,1);
    }
  }
  else {
    v12 = v21;
  }
  v5 = &mut v8 as *mut *mut *mut u64;
  v23 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCswNYa5su7Pa_12agent_skills;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v4,0x10940edea,&mut v5);
  v3 = v26;
  v2 = v25;
  if v26 <= ((v6 - v12) as *mut *mut *mut *mut u64) { // branch-flip
    if v26 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10542f860 */ panic!("kuna: unstructured goto to label_10542f860");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v12,v26,1,1);
    v12 = v21;
// label_10542f860:
    memcpy((v20 + v12) as *mut (),v2,v3 as u64);
  }
  v12 += v3 as i64;
  v21 = v12;
  if v4 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v4,1);
  }
  if v11 != 0xffffffffffffffff as *mut *mut *mut *mut u64 {
    __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v4,v17,v13);
    v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v7 = &mut v4 as *mut *mut *mut *mut u64;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10940ee00,&mut v7);
    if v4 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
    }
    v10 = v24;
    v1 = v23;
    if v24 <= ((v6 - v12) as u64) { // branch-flip
      if v24 != 0 {
        /* kuna: unstructured goto to label_10542f8f0 */ panic!("kuna: unstructured goto to label_10542f8f0");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v12,v24,1,1);
      v12 = v21;
// label_10542f8f0:
      memcpy((v20 + v12) as *mut (),v1,v10);
    }
    v21 = v12 + v10;
    if v5 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
    }
    if v11 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v11,1);
    }
  }
  __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v4,*((a1 as i64 + 0x60) as *mut u64),*((a1 as i64 + 0x68) as *mut u64));
  v22 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v7 = &mut v4 as *mut *mut *mut *mut u64;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10940ee20,&mut v7);
  if v4 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v4,1);
  }
  v10 = v24;
  v1 = v23;
  if v24 <= ((v6 - v21) as u64) { // branch-flip
    v12 = v21;
    if v24 == 0 {
      /* kuna: unstructured goto to label_10542f9a0 */ panic!("kuna: unstructured goto to label_10542f9a0");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v6,v21,v24,1,1);
  }
  v12 = v21;
  memcpy((v20 + v21) as *mut (),v1,v10);
// label_10542f9a0:
  v21 = v12 + v10;
  if v5 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
  }
  *a0 = v6;
  a0[1] = v20;
  a0[2] = v21;
  return;
}
