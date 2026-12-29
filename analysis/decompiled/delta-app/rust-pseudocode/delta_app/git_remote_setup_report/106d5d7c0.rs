// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::git_remote_setup_report
// Address: 0x106d5d7c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8hsSsqM5tuH_9delta_app23git_remote_setup_report(mut a0: *mut struct_3, mut a1: u64) // return-dupe x4
{
  let mut v1: [u8; 16]; // q0 | stack - 0xa0 | stack - 0xa8 | stack - 0xc0
  let mut v2: [i64; 2]; // stack - 0x470 | x0
  let mut v3: u64; // stack - 0xa8
  let mut v4: *mut u64; // stack - 0x90 | x23 | x8
  let mut v5: [u8; 296]; // stack - 0x320
  let mut v6: i64; // stack - 0x450 | x20
  let mut v7: [u8; 296]; // stack - 0x1f0
  let mut v8: [u8; 288]; // stack - 0x440
  let mut v9: [u8; 17]; // stack - 0x71
  let mut v10: i64; // x1
  let mut v11: *mut u8; // x1
  let mut v12: *mut *const (); // pc | x20
  let mut v13: *mut u8; // x0 | x22
  let mut v14: [u8; 16]; // x1:x0
  let mut v15: i64; // stack - 0x460 | x8
  let mut v16: i64; // stack - 0x448 | x22
  let mut v17: u8; // stack - 0x1f8
  let mut v18: u8; // stack - 0xc8
  let mut v19: u64; // stack - 0x98 | stack - 0xb0 | x8
  let mut v20: u64; // stack - 0xa0
  let mut v21: u64; // stack - 0x98 | x8
  let mut v22: i64; // stack - 0x88 | x9
  let mut v23: u32; // stack - 0x80
  let mut v24: u32; // stack - 0x7c
  
  __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v2,a1);
  v14 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v2);
  v10 = SUB168(v14,8);
  v13 = SUB168(v14,0);
  if v13 != core::ptr::null_mut__ { // branch-flip
    loop {
      v12 = *((v10 + 0x38) as *mut *mut *const ());
      (*v12)(&mut v4,v13);
      if v22 != 0x538599b255038b9e || v4 != 0x9a7e0dd12dbb9b8b as *mut u64 { // branch-flip
        (*v12)(&mut v4,v13);
        if v22 == -0x79c5a5bc7b0bf335 && v4 == 0xd330901ee8743115 as *mut u64 {
          v3 = 0;
          v20 = 1;
          v21 = 0;
          v23 = 0x60000020;
          v24 = 0;
          v22 = 0x1095538a8;
          v4 = &mut v3;
          if __RNvXsl_NtCs3D23YHuNlAj_7deltadb3gitNtB5_23AmbiguousGitRemoteErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v13,&mut v4) != 0 {
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10780bc14,0x37,v9,0x1095517e8,0x1095538d8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v1._8_8_ = v20;
          v1._0_8_ = v3;
          v19 = v21;
          __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v7,v1,0x10954f5d8);
          v18 = 0;
          v11 = v7;
          /* kuna: unstructured goto to label_106d5d954 */ panic!("kuna: unstructured goto to label_106d5d954");
        }
        (*v12)(&mut v4,v13);
        if ((v22 == 0x2ea5f531bef56dd3 && v4 == 0xdcd7c63a58933c4b as *mut u64 && (*v13 == 0x3)) && (__RNvCs8hsSsqM5tuH_9delta_app23git_remote_setup_report(&mut v6,*(&mut v13[8] as *mut i64) + 0x10), v6 != 2 || v16 != 0)) {
          /* kuna: unstructured goto to label_106d5d9d8 */ panic!("kuna: unstructured goto to label_106d5d9d8");
        }
      }
      else {
        v3 = 0;
        v20 = 1;
        v21 = 0;
        v23 = 0x60000020;
        v24 = 0;
        v22 = 0x1095538a8;
        v4 = &mut v3;
        if __RNvXs_NtNtCs3D23YHuNlAj_7deltadb6client10repositoryNtB4_21MissingGitRemoteErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v13,&mut v4) != 0 {
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10780bc14,0x37,v9,0x1095517e8,0x1095538d8);
        }
        v1._8_8_ = v20;
        v1._0_8_ = v3;
        v19 = v21;
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v5,v1,0x10954f5f0);
        v17 = 0;
        v11 = v5;
// label_106d5d954:
        memcpy(&mut v6,v11,0x130);
        if v6 != 2 || v16 != 0 {
// label_106d5d9d8:
          memcpy(&mut a0[1],v8,0x120);
          (*a0).field_0x0 = v6;
          (*a0).field_0x8 = v16;
          if v2[0] == 0 {
            return;
          }
          /* kuna: unstructured goto to label_106d5da24 */ panic!("kuna: unstructured goto to label_106d5da24");
        }
      }
      v14 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v2);
      v10 = SUB168(v14,8);
      v13 = SUB168(v14,0);
      if !(v13 != core::ptr::null_mut__) {
        break;
      }
    }
    (*a0).field_0x0 = 2;
    (*a0).field_0x8 = 0;
    if v2[0] == 0 {
      return;
    }
  }
  else {
    (*a0).field_0x0 = 2;
    (*a0).field_0x8 = 0;
    if v2[0] == 0 {
      return;
    }
  }
// label_106d5da24:
  if v15 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[0],v15 << 4,8);
  return;
}
