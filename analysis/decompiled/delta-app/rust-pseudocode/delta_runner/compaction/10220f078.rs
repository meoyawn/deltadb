// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::compaction::uses_native_compaction
// Address: 0x10220f078; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs9gzNNEMJy83_12delta_runner10compaction22uses_native_compaction(mut a0: *mut ()) -> u64 // early-return x2
{
  let mut v1: [u8; 8]; // stack - 0x58 | w8
  let mut v2: [u8; 16]; // q0 | ram 0x109615570 | ram 0x109615588 | ram 0x109615618 | stack - 0x40
  let mut v3: [*mut i64; 2]; // stack - 0x50 | x8
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: u64; // x0 | x19
  let mut v6: u64; // ram 0x109615580 | ram 0x109615598 | ram 0x109615628 | stack - 0x30 | x8
  
  __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel20upstream_provider_id(v1);
  if *((a0 as i64 + 0x12e) as *mut u8) != 0x1 { // branch-flip
    v5 = 0;
    if v1[0] <= 0x18 {
      return 0;
    }
  }
  else {
    v2._0_16_ = dat_109615570;
    v6 = dat_109615580;
    if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v1,v2) == 0 {
      v2._0_16_ = dat_109615618;
      v6 = dat_109615628;
      if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v1,v2) & 1 == 0 {
        v2._0_16_ = dat_109615588;
        v6 = dat_109615598;
        v5 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v1,v2);
        if v1[0] <= 0x18 {
          return v5;
        }
        /* kuna: unstructured goto to label_10220f114 */ panic!("kuna: unstructured goto to label_10220f114");
      }
    }
    v5 = 1;
    if v1[0] <= 0x18 {
      return 1;
    }
  }
// label_10220f114:
  v4 = *v3[0];
  *v3[0] = v4 + -1;
  LORelease();
  if v4 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v3);
  }
  return v5;
}
