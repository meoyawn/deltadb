// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::read_tool_output
// Address: 0x10339195c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsjRfj4QlNGuc_5tools16read_tool_output(mut a0: *mut i64, mut a1: i64, mut a2: i64, mut a3: u64) // return-dupe x3
{
  let mut v1: *mut u8; // x8
  let mut v2: *mut u64; // x21 | x8
  let mut v3: *mut (); // stack - 0xa8 | x23
  let mut v4: *mut i64; // d0 | stack - 0x98 | x19 | x8
  let mut v5: [u8; 48]; // stack - 0x138
  let mut v6: i64; // stack - 0x148 | x1
  let mut v7: i64; // stack - 0x108 | x8
  let mut v8: i64; // stack - 0x158 | stack - 0xf0 | x8
  let mut v9: i64; // stack - 0xc8 | x1 | x9
  let mut v10: *mut i64; // stack - 0xd8 | x11 | x8
  let mut v11: i64; // stack - 0xb0 | x22
  let mut v12: i64; // stack - 0xb0 | tmp_ldxn | x22 | x8
  let mut v13: u64; // stack - 0xa0 | x19 | x24
  let mut v14: *mut u64; // x21
  let mut v15: i64; // stack - 0xf8 | x25
  let mut v16: u64; // x27
  let mut v17: i64; // tmp_ldxn | x0 | x28 | x8
  let mut v18: u64; // stack - 0x140 | x2
  let mut v19: i64; // stack - 0x100 | x8
  let mut v20: i64; // stack - 0xf8 | x1 | x25 | x8
  let mut v21: i64; // stack - 0xe8 | x20
  let mut v22: i64; // stack - 0xe0 | x19
  let mut v23: u64; // stack - 0xd0 | x10
  let mut v24: [u8; 16]; // q0 | stack - 0xc0
  let mut v25: *mut (); // stack - 0xa8 | x23
  let mut v26: u64; // stack - 0xa0 | x24
  let mut v27: *mut *const (); // q0 | stack - 0x90
  let mut v28: *mut u8; // stack - 0x88 | x19 | x8
  let mut v29: *mut *const (); // stack - 0x80
  let mut v30: *mut *mut i64; // stack - 0x78 | x8
  let mut v31: *mut *const (); // stack - 0x70
  
  v6 = a2;
  v18 = a3;
  __RNvMs1_NtCsd3o7nXBhynO_6thread6blocksNtB7_6Thread16tool_output_text(&mut v4);
  if v4 != 0xffffffffffffffff as *mut i64 {
    *a0 = v4 as i64;
    a0[1] = v27 as i64;
    a0[2] = v28 as i64;
    return;
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v5,a1);
  v4 = &mut v6;
  v27 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v29 = __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v28 = v5;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v7,0x1093ab5b5,&mut v4);
  v4 = 0x5 as *mut i64;
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecTINtNtB1B_4sync3ArceENtNtB1B_6string6StringEENCNvCsjRfj4QlNGuc_5tools19recent_tool_outputs0EB2Q_(&mut v8,a1 + 0x10,&mut v4);
  if v22 == 0 {
    v17 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsjRfj4QlNGuc_5tools9ToolErrorE4fromB1l_(__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsjRfj4QlNGuc_5tools(&mut v7),6);
    *a0 = -1;
    a0[1] = v17;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTINtNtB7_4sync3ArceENtNtB7_6string6StringEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsjRfj4QlNGuc_5tools(&mut v8);
    if v8 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v8 * 0x28,8);
    return;
  }
  if ((v7 - v20) as u64) < 0x5f {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&mut v7,v20,0x5f,1,1);
  }
  v17 = 0;
  v1 = (v19 + v20) as *mut u8;
  *(&mut v1[0x20] as *mut u64) = s_107e8f1a4._32_8_;
  *(&mut v1[0x28] as *mut u64) = s_107e8f1a4._40_8_;
  *(&mut v1[0x30] as *mut u64) = s_107e8f1a4._48_8_;
  *(&mut v1[0x38] as *mut u64) = s_107e8f1a4._56_8_;
  *(&mut v1[0x40] as *mut u64) = s_107e8f1a4._64_8_;
  *(&mut v1[0x48] as *mut u64) = CONCAT17(s_107e8f1a4[0x4f],s_107e8f1a4._72_7_);
  *(&mut v1[0x4f] as *mut u64) = CONCAT71(s_107e8f1a4._80_7_,s_107e8f1a4[0x4f]);
  *(&mut v1[0x57] as *mut u64) = s_107e8f1a4._87_8_;
  *(v1 as *mut u64) = s_107e8f1a4._0_8_;
  *(&mut v1[8] as *mut u64) = s_107e8f1a4._8_8_;
  *(&mut v1[0x10] as *mut u64) = s_107e8f1a4._16_8_;
  *(&mut v1[0x18] as *mut u64) = s_107e8f1a4._24_8_;
  v20 += 0x5f;
  v16 = v22 * 0x28;
  loop {
    v2 = (v21 + v17) as *mut u64;
    if v2[2] == -1 {
      if v16 + -0x28 != v17 {
        v13 = ((v16 - v17) - 0x28) as u64 / 0x28;
        loop {
          v14 = &mut v2[5];
          v17 = *(*v14 as *mut i64);
          *(*v14 as *mut i64) = v17 + -1;
          LORelease();
          if v17 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v14);
          }
          if v2[7] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[8],v2[7],1);
          }
          v13 -= 1;
          v2 = v14;
          if !(v13 != 0) {
            break;
          }
        }
      }
      break;
    }
    v10 = *v2 as *mut i64;
    v23 = v2[1];
    v24._0_16_ = *(&mut v2[3] as *mut [u8; 16]);
    v27 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v28 = v5;
    v30 = &mut v10;
    v29 = __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v31 = __RNvXsV_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCsjRfj4QlNGuc_5tools;
    v9 = v2[2];
    v4 = &mut v9;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v11,0x1093ab5e9,&mut v4);
    v13 = v26;
    v3 = v25;
    v12 = v11;
    if v26 <= ((v7 - v20) as u64) { // branch-flip
      v15 = v20;
      if v26 != 0 {
        /* kuna: unstructured goto to label_103391b34 */ panic!("kuna: unstructured goto to label_103391b34");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&mut v7,v20,v26,1,1);
// label_103391b34:
      v15 = v20;
      memcpy((v19 + v20) as *mut (),v3,v13);
    }
    v20 = v15 + v13;
    if v12 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v12,1);
    }
    if v9 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24._0_8_,v9,1);
    }
    v12 = *v10;
    *v10 = v12 + -1;
    LORelease();
    if v12 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v10);
    }
    v17 += 0x28;
    if !(v16 - v17 != 0) {
      break;
    }
  }
  if v8 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v8 * 0x28,8);
  }
  v17 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsjRfj4QlNGuc_5tools9ToolErrorE4fromB1l_(__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsjRfj4QlNGuc_5tools(&mut v7),6);
  *a0 = -1;
  a0[1] = v17;
  return;
}
