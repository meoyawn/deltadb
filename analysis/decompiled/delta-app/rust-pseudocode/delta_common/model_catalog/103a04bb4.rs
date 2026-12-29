// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::model_catalog::infer_vendor
// Address: 0x103a04bb4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common13model_catalog12infer_vendor(mut a0: u64) -> u64
{
  let mut v1: u8; // stack - 0x40 | w19
  let mut v2: [u8; 8]; // stack - 0x58 | w8
  let mut v3: [u8; 8]; // q0 | ram 0x10975a878 | ram 0x10975a890 | ram 0x10975a8a8 | ram 0x10975a8c0 | ram 0x10975a8d8 | ram 0x10975a8f0 | ram 0x10975a908 | stack - 0x40 | w19 | w8
  let mut v4: [*mut i64; 2]; // stack - 0x50 | x8
  let mut v5: *mut i64; // stack - 0x38 | x0 | x8
  let mut v6: i64; // tmp_ldxn | x8
  let mut v7: u64; // stack - 0x30 | x0 | x1 | x19
  let mut v8: u64; // x0 | x19
  let mut v9: *mut i64; // stack - 0x38 | x0 | x8
  let mut v10: u64; // ram 0x10975a888 | ram 0x10975a8a0 | ram 0x10975a8b8 | ram 0x10975a8d0 | ram 0x10975a8e8 | ram 0x10975a900 | ram 0x10975a918 | stack - 0x30 | x1 | x8
  
  __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey11provider_id(v2);
  v3._0_16_ = dat_10975a878;
  v10 = dat_10975a888;
  v7 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v2,v3);
  if v7 & 1 != 0 { // branch-flip
    if 0x19 <= v3[0] {
      v6 = *v5;
      *v5 = v6 + -1;
      LORelease();
      if v6 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v3 as u64 | 8);
      }
    }
    v8 = 0;
  }
  else {
    if 0x19 <= v3[0] {
      v6 = *v5;
      *v5 = v6 + -1;
      LORelease();
      if v6 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v3 as u64 | 8);
      }
    }
    v3._0_16_ = dat_10975a890;
    v10 = dat_10975a8a0;
    v7 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v2,v3);
    if v7 & 1 != 0 { // branch-flip
      if 0x19 <= v3[0] {
        v6 = *v5;
        *v5 = v6 + -1;
        LORelease();
        if v6 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v3 as u64 | 8);
        }
      }
      v8 = 1;
    }
    else {
      if 0x19 <= v3[0] {
        v6 = *v5;
        *v5 = v6 + -1;
        LORelease();
        if v6 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v3 as u64 | 8);
        }
      }
      v3._0_16_ = dat_10975a8a8;
      v10 = dat_10975a8b8;
      if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v2,v3) & 1 == 0 {
        if 0x19 <= v3[0] {
          v6 = *v5;
          *v5 = v6 + -1;
          LORelease();
          if v6 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v3 as u64 | 8);
          }
        }
        v3._0_16_ = dat_10975a8c0;
        v10 = dat_10975a8d0;
        if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v2,v3) & 1 == 0 {
          if 0x19 <= v3[0] {
            v6 = *v5;
            *v5 = v6 + -1;
            LORelease();
            if v6 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v3 as u64 | 8);
            }
          }
          v3._0_16_ = dat_10975a8d8;
          v10 = dat_10975a8e8;
          if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v2,v3) & 1 != 0 { // branch-flip
            if 0x19 <= v3[0] {
              v6 = *v5;
              *v5 = v6 + -1;
              LORelease();
              if v6 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v3 as u64 | 8);
              }
            }
            v8 = 3;
          }
          else {
            v3._0_16_ = dat_10975a8f0;
            v10 = dat_10975a900;
            if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v2,v3) & 1 == 0 {
              v3._0_16_ = dat_10975a908;
              v10 = dat_10975a918;
              if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v2,v3) & 1 == 0 {
                __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey8model_id(v3,a0);
                v1 = v3[0];
                v7 = v3[0] as u64;
                v6 = v7 - 0x17;
                if v3[0] <= 0x17 {
                  v6 = 0;
                }
                if v6 != 0 { // branch-flip
                  v7 = v10;
                  if v6 != 1 { // branch-flip
                    v9 = &mut v5[2];
                  }
                  else {
                    v9 = v5;
                  }
                }
                else {
                  v9 = (v3 as u64 | 1) as *mut i64;
                }
                v8 = __RNvNtCs5yj3heXl1W2_12delta_common13model_catalog26infer_vendor_from_model_id(v9,v7);
                if 0x19 <= v1 {
                  v6 = *v5;
                  *v5 = v6 + -1;
                  LORelease();
                  if v6 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v5);
                  }
                }
                /* kuna: unstructured goto to label_103a04da4 */ panic!("kuna: unstructured goto to label_103a04da4");
              }
            }
            v8 = 4;
          }
          /* kuna: unstructured goto to label_103a04da4 */ panic!("kuna: unstructured goto to label_103a04da4");
        }
      }
      if 0x19 <= v3[0] {
        v6 = *v5;
        *v5 = v6 + -1;
        LORelease();
        if v6 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v3 as u64 | 8);
        }
      }
      v8 = 2;
    }
  }
// label_103a04da4:
  if 0x19 <= v2[0] {
    v6 = *v4[0];
    *v4[0] = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v4);
    }
  }
  return v8;
}
