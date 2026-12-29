// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::ThreadToolCache>::capture_tool_output
// Address: 0x103394638; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs5_CsjRfj4QlNGuc_5toolsNtB5_15ThreadToolCache19capture_tool_output(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut struct_123, mut a3: u64)
{
  let mut v1: [u8; 16]; // q2 | stack - 0x88 | stack - 0x90 | x1:x0
  let mut v2: *mut i64; // stack - 0xf0 | x22
  let mut v3: u64; // d0 | stack - 0x140 | stack - 0x180 | x8
  let mut v4: u64; // d0 | stack - 0x140
  let mut v5: u64; // d0 | d1 | stack - 0x180 | stack - 0xa0
  let mut v6: *mut i64; // q0 | q1 | stack - 0x178 | stack - 0x98 | stack - 0xf0 | x0 | x8
  let mut v7: *mut i64; // stack - 0x98 | stack - 0xf0 | x0 | x22 | x8
  let mut v8: *mut i64; // stack - 0x100 | stack - 0xf0 | x22
  let mut v9: u64; // q1 | stack - 0x128 | stack - 0x168
  let mut v10: [u8; 8]; // stack - 0xb8
  let mut v11: i64; // tmp_ldxn | x0 | x22 | x23 | x8
  let mut v12: u64; // x0
  let mut v13: *mut u64; // x0 | x26
  let mut v14: i64; // stack - 0xe8 | tmp_ldxn | x1 | x22 | x23 | x25 | x8
  let mut v15: u64; // q0 | x2
  let mut v16: u8; // w21
  let mut v17: i64; // x23
  let mut v18: i64; // x24
  let mut v19: *mut i64; // q0 | stack - 0x138 | stack - 0x178
  let mut v20: i64; // d1 | stack - 0x130 | stack - 0x170 | x8
  let mut v21: [u8; 16]; // q0 | stack - 0x120 | stack - 0x160
  let mut v22: [u8; 16]; // q1 | stack - 0x110 | stack - 0x150
  let mut v23: *mut i64; // q0 | stack - 0x138
  let mut v24: i64; // d1 | stack - 0x130
  let mut v25: u64; // q1 | stack - 0x128
  let mut v26: [u8; 16]; // q0 | stack - 0x120
  let mut v27: [u8; 16]; // q1 | stack - 0x110
  let mut v28: i64; // stack - 0xe8 | stack - 0xf8 | x23
  let mut v29: i64; // stack - 0x90 | stack - 0xe8 | x1 | x23 | x9
  let mut v30: *mut i64; // stack - 0xb0 | stack - 0xf0 | x22
  let mut v31: i64; // stack - 0xa8 | stack - 0xe8 | x23
  let mut v32: i64; // d1 | stack - 0x170 | stack - 0x90 | stack - 0xe8 | x1 | x9
  let mut v33: u64; // q1 | stack - 0x168 | stack - 0x88
  let mut v34: [u8; 16]; // q0 | stack - 0x160 | stack - 0x80
  let mut v35: [u8; 16]; // q1 | stack - 0x150 | stack - 0x70
  
  v18 = *((a1 as i64 + 0x10) as *mut i64);
  if *((v18 + 0x10) as *mut i64) != 0 {
    __RNvMs4_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_20ToolOutputProjection17without_retention(a2); // tail-call
    return;
  }
  *((v18 + 0x10) as *mut u64) = 0xffffffffffffffff;
  if (*a2).field_0x0 != b'\0' { // branch-flip
    if (*a2).field_0x0 != 0x1 {
      v15 = (*a2).field_0x10;
      *a0 = (*a2).field_0x8;
      a0[1] = v15;
      a0[2] = (*a2).field_0x18;
// label_10339493c:
      *((v18 + 0x10) as *mut i64) = *((v18 + 0x10) as *mut i64) + 1;
      return;
    }
    v14 = (*a2).field_0x8;
    v11 = (*a2).field_0x10;
    v17 = (*a2).field_0x18;
    v16 = (*a2).field_0x1;
    __RNvMs7_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_18ToolOutputArtifact12from_records(&mut v4,v11,v17);
    if v17 != 0 {
      v13 = (v11 + 8) as *mut u64;
      loop {
        if v13[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v13,v13[-1],1);
        }
        v13 = &mut v13[3];
        v17 -= 1;
        if !(v17 != 0) {
          break;
        }
      }
    }
    if v14 == 0 {
      /* kuna: unstructured goto to label_103394748 */ panic!("kuna: unstructured goto to label_103394748");
    }
    v14 *= 0x18;
    v15 = 8;
  }
  else {
    v14 = (*a2).field_0x8;
    v11 = (*a2).field_0x10;
    v16 = (*a2).field_0x1;
    __RNvMs7_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_18ToolOutputArtifact9from_text(&mut v4,v11,(*a2).field_0x18);
    if v14 == 0 {
      /* kuna: unstructured goto to label_103394748 */ panic!("kuna: unstructured goto to label_103394748");
    }
    v15 = 1;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v14,v15);
// label_103394748:
  v3 = v4;
  v19 = v23;
  v20 = v24;
  v9 = v25;
  v21._0_16_ = v26._0_16_;
  v22._0_16_ = v27._0_16_;
  v1._0_16_ = __RNvMNtCsd3o7nXBhynO_6thread11tool_outputNtB2_16ToolOutputHandle6random();
  v29 = SUB168(v1._0_16_,8);
  v7 = SUB168(v1._0_16_,0);
  v14 = *v7;
  *v7 = v14 + 1;
  loop {
    if v14 <= -1 {
      (*(SoftwareBreakpoint(1,0x103394978) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v5 &= 0xffffffffffffff00;
    v6 = v7;
    v32 = v29;
    if __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsjRfj4QlNGuc_5tools18ToolOutputCacheKeyTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsd3o7nXBhynO_6thread11tool_output18ToolOutputArtifactENtB25_16ToolOutputOriginEE12get_index_ofBO_EBQ_(v18 + 0x18,&mut v5) != 1 {
      if v5 & 1 == 0 {
        v14 = *v6;
        *v6 = v14 + -1;
        LORelease();
        if v14 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v6);
        }
      }
      v14 = v29;
      v2 = v7;
      v8 = v7;
      v28 = v29;
      v11 = *v7;
      *v7 = v11 + 1;
      if 0 <= v11 {
        __RNvMs7_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_18ToolOutputArtifact12initial_page(&mut v7,&mut v3,v7,v29,v16);
        if (v20 as i32 - (v20 != 0) as u32 == 1 || (v12 = __RNvMs7_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_18ToolOutputArtifact8byte_len(&mut v3), *((v18 + 0x68) as *mut u64) < v12)) {
          __RNvMs4_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_20ToolOutputProjection20from_unretained_page(a0,&mut v7);
          v14 = *v2;
          *v2 = v14 + -1;
          LORelease();
          if v14 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v8);
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsjRfj4QlNGuc_5tools(&mut v9);
          if v3 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v3 << 3,8);
          }
          /* kuna: unstructured goto to label_10339493c */ panic!("kuna: unstructured goto to label_10339493c");
        }
        v30 = v2;
        v31 = v14;
        v10[0] = 0;
        v5 = v3;
        v6 = v19;
        v32 = v20;
        v33 = v9;
        v34._0_16_ = v21._0_16_;
        v35._0_16_ = v22._0_16_;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8) as *mut u64;
        if v13 != core::ptr::null_mut__ {
          v1._8_8_ = v33;
          v1._0_8_ = v32;
          *v13 = 1;
          v13[1] = 1;
          v13[2] = v5;
          v13[3] = v6 as u64;
          *(&mut v13[4] as *mut [u8; 16]) = v1._0_16_;
          *(&mut v13[6] as *mut [u8; 16]) = v34._0_16_;
          *(&mut v13[8] as *mut [u8; 16]) = v35._0_16_;
          __RNvMs7_CsjRfj4QlNGuc_5toolsNtB5_15ToolOutputCache6insert(v18 + 0x18,v10,v13,a3);
          __RNvMs4_NtCsd3o7nXBhynO_6thread11tool_outputNtB5_20ToolOutputProjection18from_retained_page(a0,&mut v7);
          /* kuna: unstructured goto to label_10339493c */ panic!("kuna: unstructured goto to label_10339493c");
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
      }
      (*(SoftwareBreakpoint(1,0x103394978) as *mut *const ()))();
      return;
    }
    if v5 & 1 == 0 {
      v14 = *v6;
      *v6 = v14 + -1;
      LORelease();
      if v14 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v6);
      }
    }
    v14 = *v7;
    *v7 = v14 + -1;
    LORelease();
    if v14 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v7);
    }
    v1._0_16_ = __RNvMNtCsd3o7nXBhynO_6thread11tool_outputNtB2_16ToolOutputHandle6random();
    v29 = SUB168(v1._0_16_,8);
    v7 = SUB168(v1._0_16_,0);
    v14 = *v7;
    *v7 = v14 + 1;
  }
}
