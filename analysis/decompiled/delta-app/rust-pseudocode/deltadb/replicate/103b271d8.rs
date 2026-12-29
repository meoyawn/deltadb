// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::replicate::TypeRegistry>::register::<thread::ThreadData>
// Address: 0x103b271d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtB6_12TypeRegistry8registerNtCsd3o7nXBhynO_6thread10ThreadDataECs5yj3heXl1W2_12delta_common(mut a0: *mut i64, mut a1: *mut (), mut a2: u64) // return-dupe
{
  let mut v1: i64; // x8
  let mut v2: *mut i64; // tmp
  let mut v3: i64; // x22
  let mut v4: *mut u8; // stack - 0x90 | x1 | x21
  let mut v5: *mut *mut u8; // sp | stack - 0x70 | x8
  let mut v6: *mut u8; // stack - 0x80
  let mut v7: *mut (); // x0
  let mut v8: *mut u64; // x8
  let mut v9: i64; // x23
  let mut v10: *mut i64; // x26
  let mut v11: *mut i64; // x26
  let mut v12: i64; // x27
  let mut v13: u64; // stack - 0x88 | x2 | x20
  let mut v14: u64; // stack - 0x78
  let mut v15: *mut *const (); // stack - 0x68
  
  v9 = a0[1];
  v3 = a0[2];
  v12 = v3 * 0x48;
  v11 = (v9 + 0x38) as *mut i64;
  v4 = a1;
  v13 = a2;
  loop {
    if v12 == 0 {
// label_103b272ac:
      if v3 == *a0 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb9replicate14RegisteredTypeE8grow_oneCs8Xwf1g8Uyxg_8tools_ui(a0);
        v9 = a0[1];
      }
      v8 = (v9 + v3 * 0x48) as *mut u64;
      *v8 = a1 as u64;
      v8[1] = a2;
      v8[2] = 0x1082a1408 as u64;
      v8[3] = 0x12;
      v8[4] = __RNvYNCINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtBb_12TypeRegistry8registerNtCsd3o7nXBhynO_6thread10ThreadDataE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRDNtNtB1T_3any3AnyEL_RNtNtBd_15replica_context14ReplicaContextEE9call_onceCs5yj3heXl1W2_12delta_common as u64;
      v8[5] = __RNvYNCINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtBb_12TypeRegistry8registerNtCsd3o7nXBhynO_6thread10ThreadDataEs_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesQNtNtBd_15replica_context14ReplicaContextEE9call_onceCs5yj3heXl1W2_12delta_common as u64;
      v8[6] = __RNvYNCINvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtBb_12TypeRegistry8registerNtCsd3o7nXBhynO_6thread10ThreadDataEs0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtNtCscrEF41KkH36_9versioned6schema15SchemaCollectorEE9call_onceCs5yj3heXl1W2_12delta_common as u64;
      v8[7] = dat_1082a13f8;
      v8[8] = dat_1082a1400;
      a0[2] = v3 + 1;
      return;
    }
    if (v11[-6] == a2 && (v7 = v11[-7] as *mut (), memcmp(v7,a1,a2) == 0)) {
      if v11[1] == 0x359d1b76e67df791 && *v11 == -0x289f5ae76389e3cc {
        return;
      }
      v15 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      v5 = &mut v4;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1093ba48a,&mut v5,0x109766c98);
      /* kuna: unstructured goto to label_103b272ac */ panic!("kuna: unstructured goto to label_103b272ac");
    }
    v10 = &mut v11[9];
    v1 = *v11;
    v2 = &mut v11[1];
    v12 -= 0x48;
    v11 = v10;
    if *v2 == 0x359d1b76e67df791 && v1 == -0x289f5ae76389e3cc {
      v6 = _thread::ThreadData_;
      v14 = 0x12;
      v5 = &mut v6;
      v15 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1093ba438,&mut v5,0x109766c80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
}
