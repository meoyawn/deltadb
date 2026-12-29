// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::connection_indicator::summary_wording
// Address: 0x1009012cc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app20connection_indicator15summary_wording(mut a0: *mut (), mut a1: *mut i64)
{
  let mut v1: *mut i64; // stack - 0x50 | x8
  let mut v2: i64; // stack - 0x48 | x1
  let mut v3: *mut u8; // sp | stack - 0x30
  let mut v4: u64; // x0
  let mut v5: u64; // x1
  let mut v6: u8; // w8
  let mut v7: i64; // x8
  let mut v8: u64; // stack - 0x40 | x20
  let mut v9: u64; // stack - 0x38 | x1
  let mut v10: *mut *const (); // stack - 0x28
  
  v3 = &mut v1;
  v7 = *a1;
  if 3 <= v7 { // branch-flip
    if 4 < v7 {
      if v7 != 5 { // branch-flip
        v1 = &mut a1[1];
        v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v2,0x10935f99f,&mut v3);
        v4 = 0x10778e0c0;
        v5 = 0xf;
      }
      else {
        v1 = &mut a1[1];
        v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
        v3 = &mut v1;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v2,0x10935f987,&mut v3);
        v4 = 0x10778e0af;
        v5 = 0x11;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,v4,v5);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0 as i64 + 0x18,v8,v9);
      if v2 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v2,1);
      }
// label_1009014ac:
      v6 = 3;
      /* kuna: unstructured goto to label_1009014b0 */ panic!("kuna: unstructured goto to label_1009014b0");
    }
    if v7 != 3 {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x10778e087,9);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0 as i64 + 0x18,0x10778e090,0x1f);
      v6 = 1;
      /* kuna: unstructured goto to label_1009014b0 */ panic!("kuna: unstructured goto to label_1009014b0");
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x10778e05f,10);
    v4 = 0x10778e069;
    v5 = 0x1e;
  }
  else {
    if v7 == 0 {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x10778dfef,7);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0 as i64 + 0x18,0x10778dff6,0x1d);
      /* kuna: unstructured goto to label_1009014ac */ panic!("kuna: unstructured goto to label_1009014ac");
    }
    if v7 == 1 {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x10778e013,10);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0 as i64 + 0x18,0x10778e01d,0x1b);
      *((a0 as i64 + 0x58) as *mut u8) = 0;
      *((a0 as i64 + 0x30) as *mut u8) = 0xff;
      return;
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x10778e038,10);
    v4 = 0x10778e042;
    v5 = 0x1d;
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0 as i64 + 0x18,v4,v5);
  v6 = 2;
// label_1009014b0:
  *((a0 as i64 + 0x58) as *mut u8) = v6;
  *((a0 as i64 + 0x30) as *mut u8) = 0xff;
  return;
}
