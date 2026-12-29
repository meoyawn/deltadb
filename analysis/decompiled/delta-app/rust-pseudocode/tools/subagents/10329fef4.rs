// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::subagents::describe_agent_profiles_in_tool_definitions
// Address: 0x10329fef4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools9subagents43describe_agent_profiles_in_tool_definitions(mut a0: *mut (), mut a1: i64, mut a2: *mut ())
{
  let mut v1: i64; // stack - 0x198 | x25
  let mut v2: i64; // stack - 0x1a0 | x23 | x27
  let mut v3: *mut u8; // stack - 0x108 | x25
  let mut v4: u64; // stack - 0x100 | x25 | x26
  let mut v5: u64; // stack - 0xf8 | x27
  let mut v6: *mut *const (); // stack - 0xb8 | x22
  let mut v7: *mut *mut u8; // stack - 0xb0 | x23
  let mut v8: [u8; 16]; // q0 | q1 | stack - 0x170 | stack - 0xc0 | x1
  let mut v9: *mut u8; // stack - 0x108 | x25 | x8
  let mut v10: i64; // stack - 0xc0 | x1 | x19
  let mut v11: *mut u8; // stack - 0x120 | x8 | x9
  let mut v12: i64; // stack - 0x188 | x20 | x8
  let mut v13: [u8; 16]; // q0 | stack - 0x100 | stack - 0x188 | x1 | x25 | x26 | x27
  let mut v14: bool; // tmpzr | zr
  let mut v15: i64; // stack - 0x178 | x0 | x21
  let mut v16: *mut i64; // stack - 0x190 | x0 | x24 | x8
  let mut v17: *mut u8; // stack - 0x180 | x0 | x22
  let mut v18: *mut u32; // x0
  let mut v19: i64; // stack - 0x188 | stack - 0xc0 | x19 | x20 | x8
  let mut v20: i64; // stack - 0x1a0 | x23 | x27
  let mut v21: *mut u8; // stack - 0x180 | x0 | x22 | x8
  let mut v22: i64; // stack - 0x178 | x21 | x8
  let mut v23: [u8; 16]; // q0 | stack - 0x160
  let mut v24: *mut *const (); // d0 | stack - 0x150 | stack - 0x98
  let mut v25: u64; // q0 | stack - 0x148 | stack - 0x90
  let mut v26: u64; // d1 | stack - 0x140
  let mut v27: u64; // q1 | stack - 0x138 | stack - 0x80
  let mut v28: u64; // stack - 0x130 | stack - 0x78 | x8
  let mut v29: *mut u8; // stack - 0x118 | x0 | x9
  let mut v30: u64; // stack - 0x110
  let mut v31: i64; // stack - 0x178 | stack - 0xf0 | x8
  let mut v32: *mut *const (); // stack - 0xa8 | stack - 0xb8 | x22 | x9
  let mut v33: *mut *mut u8; // stack - 0x160 | stack - 0xa0 | stack - 0xb0 | x23 | x8
  let mut v34: *mut *const (); // stack - 0xa8 | stack - 0xb8 | x9
  let mut v35: *mut u8; // stack - 0xa0 | x20
  let mut v36: *mut *const (); // d0 | stack - 0x98 | x10
  let mut v37: u64; // q0 | stack - 0x90
  let mut v38: u16; // stack - 0x88
  let mut v39: [u8; 6]; // stack - 0x86
  let mut v40: u64; // q1 | stack - 0x80
  let mut v41: u64; // stack - 0x78 | x8
  
  if a1 == 0 {
    return;
  }
  a1 *= 0x78;
  v16 = (a0 as i64 + 0x30) as *mut i64;
  loop {
    if v16[-4] != 0xf { // branch-flip
      if (v16[-4] == 0xe && (*(v16[-5] as *mut i64) == 0x75735f6e77617073 && *((v16[-5] + 6) as *mut i64) == 0x746e656761627573)) {
// label_10329ffac:
        if *v16 == -1 {
          return;
        }
        v15 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_propertiesprofileWhich_kind_of_subagent_to_start__Choose_by_what_the_work_is__not_by_model__nsharedworkerdescription_,10,v16);
        if v15 == 0 {
          return;
        }
        v16 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_profileWhich_kind_of_subagent_to_start__Choose_by_what_the_work_is__not_by_model__nsharedworkerdescription_,7,v15) as *mut i64;
        if v16 == core::ptr::null_mut__ {
          return;
        }
        if *v16 <= -1 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4b,1) as *mut u8;
        if v17 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x4b);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb); // return-dupe
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *(&mut v17[0x20] as *mut u64) = s_107e8ab85._253_8_;
        *(&mut v17[0x28] as *mut u64) = s_107e8ab85._261_8_;
        *(&mut v17[0x30] as *mut u64) = s_107e8ab85._269_8_;
        *(&mut v17[0x38] as *mut u64) = CONCAT53(s_107e8ab85._280_5_,s_107e8ab85._277_3_);
        *(&mut v17[0x3b] as *mut u64) = CONCAT35(s_107e8ab85._285_3_,s_107e8ab85._280_5_);
        *(&mut v17[0x43] as *mut u64) = s_107e8ab85._288_8_;
        *(v17 as *mut u64) = s_107e8ab85._221_8_;
        *(&mut v17[8] as *mut u64) = s_107e8ab85._229_8_;
        *(&mut v17[0x10] as *mut [u8; 16]) = s_107e8ab85._237_16_;
        v12 = 0x4b;
        v21 = v17;
        v1 = *((a2 as i64 + 8) as *mut i64);
        v2 = *((a2 as i64 + 0x10) as *mut i64) * 0xf0;
        v15 = 0x4b;
        v22 = 0x4b;
        v19 = 0x4b;
        if *((a2 as i64 + 0x10) as *mut i64) == 0 {
          /* kuna: unstructured goto to label_1032a01e4 */ panic!("kuna: unstructured goto to label_1032a01e4");
        }
        v19 = v1 + 0xc0;
        v15 = 0x4b;
        v20 = v2;
        /* kuna: unstructured goto to label_1032a008c */ panic!("kuna: unstructured goto to label_1032a008c");
      }
    }
    else if *(v16[-5] as *mut i64) == 0x75735f6e77617073 && *((v16[-5] + 7) as *mut i64) == 0x6461657268746275 {
      /* kuna: unstructured goto to label_10329ffac */ panic!("kuna: unstructured goto to label_10329ffac");
    }
    v16 = &mut v16[0xf];
    a1 -= 0x78;
    if a1 == 0 {
      return;
    }
  }
// label_1032a008c:
  loop {
    v33 = *((v19 + -0xa0) as *mut *mut *mut u8);
    v32 = *((v19 + -0x98) as *mut *mut *const ());
    v36 = (v33 as i64 + v32 as i64) as i64;
    v10 = 0;
    v37 = 0;
    v38 = 1;
    v34 = v32;
    v35 = v33 as *mut u8;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCsjRfj4QlNGuc_5tools(&mut v9,&mut v10);
    v4 = v13._0_8_;
    __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECsjRfj4QlNGuc_5tools(&mut v10,v13._0_8_,v13._8_8_,0x107e8a7df,1);
    v8._8_8_ = v32 as u64;
    v8._0_8_ = v10;
    v23._0_8_ = v33 as u64;
    if v9 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,(v9 as i64) << 4,8);
    }
    v14 = *((v19 + 0x14) as *mut u8) == b'\0';
    v11 = _isolatedtask_;
    if v14 {
      v11 = _sharedworkerdescription_;
    }
    v29 = 0x8 as *mut u8;
    if v14 {
      v29 = 0x6 as *mut u8;
    }
    v33 = &mut v11;
    v32 = __RNvXs_CshTRkAf01xzq_14agent_profilesNtB4_14AgentProfileIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
    v36 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v10 = v19;
    v35 = v8;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v9,0x1093aa677,&mut v10);
    v3 = v9;
    v4 = v13._0_8_;
    v5 = v13._8_8_;
    if (v13._8_8_ as u64) <= ((v12 - v15) as u64) { // branch-flip
      if v13._8_8_ != 0 {
        /* kuna: unstructured goto to label_1032a0178 */ panic!("kuna: unstructured goto to label_1032a0178");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&mut v12,v15,v13._8_8_,1,1);
      v15 = v22;
      v17 = v21;
// label_1032a0178:
      memcpy(&mut v17[v15],v4 as *mut (),v5);
    }
    v15 += v5;
    v22 = v15;
    if v3 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3,1);
    }
    if v8._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8._8_8_,v8._0_8_,1);
    }
    v19 += 0xf0;
    v20 -= 0xf0;
    if !(v20 != 0) {
      break;
    }
  }
  v19 = v12;
// label_1032a01e4:
  v8._8_8_ = 6;
  v8._0_8_ = 0x107e8acb3;
  v9 = v8;
  v13._0_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools as u64;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v10,0x1093aa692,&mut v9);
  v7 = v33;
  v6 = v32;
  if v33 <= ((v19 - v15) as *mut *mut u8) { // branch-flip
    if v33 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1032a0244 */ panic!("kuna: unstructured goto to label_1032a0244");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&mut v12,v15,v33,1,1);
    v15 = v22;
  }
  memcpy(&mut v21[v15],v6,v7 as u64);
// label_1032a0244:
  v22 = v15 + v7 as i64;
  if v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v10,1);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u8;
  if v17 != core::ptr::null_mut__ { // branch-flip
    v17[7] = b't';
    v17[8] = b'i';
    v17[9] = b'o';
    v17[10] = b'n';
    *(v17 as *mut u64) = s_107e8ab85._308_8_;
    v11 = 0xb as *mut u8;
    v29 = v17;
    v30 = 0xb;
    v13._8_8_ = v21 as u64;
    v13._0_8_ = v12;
    v31 = v22;
    v9 = 0x8000000000000003 as *mut u8;
    __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsjRfj4QlNGuc_5tools(&mut v10,v16,&mut v11,&mut v9);
    v26 = CONCAT62(v39,v38);
    v24 = v36;
    v25 = v37;
    v27 = v40;
    v28 = v41;
    v8._8_8_ = v33 as u64;
    v8._0_8_ = v32 as u64;
    v23._8_8_ = v35 as u64;
    v23._0_8_ = v34 as u64;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECsjRfj4QlNGuc_5tools(v8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
    if v18 != core::ptr::null_mut__ {
      *v18 = 0x6d756e65;
      v11 = 0x4 as *mut u8;
      v29 = v18 as *mut u8;
      v30 = 4;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtCsdUSM20XaA0S_8indexmap3map4iter6ValuesNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB3M_12AgentProfileENCNvNtCsjRfj4QlNGuc_5tools9subagents43describe_agent_profiles_in_tool_definitionss0_0EE9from_iterB4X_(v13,v1,v1 + v2);
      v9 = 0x8000000000000004 as *mut u8;
      __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsjRfj4QlNGuc_5tools(&mut v10,v16,&mut v11,&mut v9);
      v26 = CONCAT62(v39,v38);
      v24 = v36;
      v25 = v37;
      v27 = v40;
      v28 = v41;
      v8._8_8_ = v33 as u64;
      v8._0_8_ = v32 as u64;
      v23._8_8_ = v35 as u64;
      v23._0_8_ = v34 as u64;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECsjRfj4QlNGuc_5tools(v8);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
}
