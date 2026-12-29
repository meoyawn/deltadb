// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::onboarding::ZedOrganization>::new::<alloc::sync::Arc<str>, alloc::sync::Arc<str>, &str>
// Address: 0x10082f000; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs0_NtCs5yj3heXl1W2_12delta_common10onboardingNtB6_15ZedOrganization3newINtNtCshxvaOLs88l5_5alloc4sync3ArceEB1c_ReECs8hsSsqM5tuH_9delta_app(mut a0: *mut struct_54, mut a1: *mut i64, mut a2: u64, mut a3: *mut i64, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: u8, mut a8: u8)
{
  let mut v1: u8; // stack - 0x78
  let mut v2: [u8; 7]; // stack - 0x70
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: u64; // stack - 0x68 | x0 | x1 | x10 | x19 | x22 | x23 | x24 | x26 | x3
  let mut v5: u64; // x2
  let mut v6: u64; // stack - 0x68 | x0 | x1 | x10 | x19 | x22 | x23 | x24 | x26 | x3
  let mut v7: u8; // w19
  let mut v8: *mut i64; // stack - 0x70 | x0 | x19 | x27
  let mut v9: *mut i64; // x20 | x24
  let mut v10: u8; // stack - 0x94 | w26
  let mut v11: u32; // stack - 0x88 | w8
  let mut v12: [u8; 3]; // stack - 0x84
  let mut v13: u32; // stack - 0x80 | w8
  let mut v14: [u8; 3]; // stack - 0x7c
  let mut v15: u16; // stack - 0x77
  let mut v16: u32; // stack - 0x75 | stack - 0x7d | stack - 0x85 | w8
  let mut v17: u8; // stack - 0x71
  let mut v18: u8; // stack - 0x69
  let mut v19: [u8; 7]; // stack - 0x68
  let mut v20: u8; // stack - 0x61
  
  if 0x18 <= a2 { // branch-flip
    if a2 <= 0xa0 {
      v4 = 0;
      v6 = a2;
      if 0x20 <= a2 {
        v6 = 0x20;
      }
      loop {
        if *((a1 as i64 + v4 + 0x10) as *mut u8) != b'\n' {
          /* kuna: unstructured goto to label_10082f17c */ panic!("kuna: unstructured goto to label_10082f17c");
        }
        v4 += 1;
        if !(v6 != v4) {
          break;
        }
      }
      v4 = v6;
// label_10082f17c:
      if a2 - v4 <= 0x80 {
        if a2 < v4 {
          v4 = __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v4,a2,a2,0x109508dc0); // return-dupe
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v4,a4,a4,0x109508dc0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v6 = v4;
        loop {
          if a2 == v6 {
            v6 = (a2 - v4) + 0x20;
            v5 = -v4 + 0x20;
            if v6 < v5 {
              /* kuna: unstructured goto to label_10082f2fc */ panic!("kuna: unstructured goto to label_10082f2fc");
            }
            v8 = &mut _________________________________________________________________________________________________________________________________unknowngit_objects_unavailableissue_codefailure_kind_[-v4] as *mut i64;
            v10 = 0x18;
            v4 = a2;
            /* kuna: unstructured goto to label_10082f084 */ panic!("kuna: unstructured goto to label_10082f084");
          }
          v3 = v6 + 0x10;
          v6 += 1;
          if !(*((a1 as i64 + v3) as *mut u8) == b' ') {
            break;
          }
        }
      }
    }
    v10 = 0x19;
    v8 = a1;
  }
  else {
    v17 = 0;
    v16 = 0;
    v15 = 0;
    v1 = 0;
    v2 = 0;
    v19 = 0;
    v18 = 0;
    memcpy(&mut v1,&mut a1[2],a2);
    v12 = ((v16 as u32) >> 8) as [u8; 3];
    v11._3_1_ = v16 as u8;
    v11 = CONCAT13(v11._3_1_,CONCAT21(v15,v1));
    v8 = CONCAT71(v2,v17) as *mut i64;
    v10 = a2 as u8;
    v4 = CONCAT71(v19,v18);
// label_10082f084:
    v18 = ((a1 as u64) >> 0x38) as u8;
    v2 = SUB87(a1,0);
    v20 = (a2 >> 0x38) as u8;
    v19 = a2 as [u8; 7];
    v1 = 0x19;
    v3 = *a1;
    *a1 = v3 + -1;
    LORelease();
    a2 = v4;
    if v3 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v2);
    }
  }
  if 0x18 <= a4 { // branch-flip
    if a4 <= 0xa0 {
      v4 = 0;
      v6 = a4;
      if 0x20 <= a4 {
        v6 = 0x20;
      }
      loop {
        if *((a3 as i64 + v4 + 0x10) as *mut u8) != b'\n' {
          /* kuna: unstructured goto to label_10082f1f4 */ panic!("kuna: unstructured goto to label_10082f1f4");
        }
        v4 += 1;
        if !(v6 != v4) {
          break;
        }
      }
      v4 = v6;
// label_10082f1f4:
      if a4 - v4 <= 0x80 {
        if a4 < v4 {
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v4,a4,a4,0x109508dc0);
        }
        v6 = v4;
        loop {
          if a4 == v6 {
            v6 = (a4 - v4) + 0x20;
            v5 = -v4 + 0x20;
            if v6 < v5 {
              /* kuna: unstructured goto to label_10082f2fc */ panic!("kuna: unstructured goto to label_10082f2fc");
            }
            v9 = &mut _________________________________________________________________________________________________________________________________unknowngit_objects_unavailableissue_codefailure_kind_[-v4] as *mut i64;
            v4 = 0x18;
            v6 = a4;
            /* kuna: unstructured goto to label_10082f104 */ panic!("kuna: unstructured goto to label_10082f104");
          }
          v3 = v6 + 0x10;
          v6 += 1;
          if !(*((a3 as i64 + v3) as *mut u8) == b' ') {
            break;
          }
        }
      }
    }
    v7 = 0x19;
  }
  else {
    v17 = 0;
    v16 = 0;
    v15 = 0;
    v1 = 0;
    v2 = 0;
    v19 = 0;
    v18 = 0;
    memcpy(&mut v1,&mut a3[2],a4);
    v14 = ((v16 as u32) >> 8) as [u8; 3];
    v13._3_1_ = v16 as u8;
    v13 = CONCAT13(v13._3_1_,CONCAT21(v15,v1));
    v9 = CONCAT71(v2,v17) as *mut i64;
    v4 = a4;
    v6 = CONCAT71(v19,v18);
// label_10082f104:
    v7 = v4 as u8;
    v18 = ((a3 as u64) >> 0x38) as u8;
    v2 = SUB87(a3,0);
    v20 = (a4 >> 0x38) as u8;
    v19 = a4 as [u8; 7];
    v1 = 0x19;
    v3 = *a3;
    *a3 = v3 + -1;
    LORelease();
    if v3 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v2);
    }
    a3 = v9;
    a4 = v6;
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new((*a0).field_0x30,a5,a6);
  (*a0).field_0x0 = v10;
  *((*a0).field_0x1 as *mut u32) = v11;
  v11._3_1_ = ((v11 as u32) >> 0x18) as u8;
  (*a0).field_0x4 = CONCAT31(v12,v11._3_1_);
  (*a0).field_0x8 = v8;
  (*a0).field_0x10 = a2;
  (*a0).field_0x18 = v7;
  *((*a0).field_0x19 as *mut u32) = v13;
  (*a0).field_0x1c = CONCAT31(v14,v13._3_1_);
  (*a0).field_0x20 = a3;
  (*a0).field_0x28 = a4;
  (*a0).field_0x48 = a7;
  (*a0).field_0x49 = a8;
  return;
// label_10082f2fc:
  v4 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(__n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________unknowngit_objects_unavailableissue_codefailure_kind_,0xa0,v5,v6,0x109508da8);
  v4 = __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v4,a2,a2,0x109508dc0);
  __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v4,a4,a4,0x109508dc0);
}
