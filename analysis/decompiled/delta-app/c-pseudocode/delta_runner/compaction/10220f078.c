// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::compaction::uses_native_compaction
// Address: 0x10220f078; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCs9gzNNEMJy83_12delta_runner10compaction22uses_native_compaction(void *a0) // early-return x2
{
  unsigned char v1 [8]; // stack - 0x58 | w8
  char v2 [16]; // q0 | ram 0x109615570 | ram 0x109615588 | ram 0x109615618 | stack - 0x40
  long *v3 [2]; // stack - 0x50 | x8
  long v4; // tmp_ldxn | x8
  unsigned long v5; // x0 | x19
  unsigned long v6; // ram 0x109615580 | ram 0x109615598 | ram 0x109615628 | stack - 0x30 | x8
  
  __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel20upstream_provider_id(v1);
  if (((char *)a0)[0x12e] != '\x01') { // branch-flip
    v5 = 0;
    if (v1[0] <= 0x18)
      return 0;
  }
  else {
    memcpy(&v2,&dat_109615570,0x10);
    v6 = dat_109615580;
    if (!__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v1,v2)) {
      memcpy(&v2,&dat_109615618,0x10);
      v6 = dat_109615628;
      if (!(__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v1,v2) & 1)) {
        memcpy(&v2,&dat_109615588,0x10);
        v6 = dat_109615598;
        v5 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v1,v2);
        if (v1[0] <= 0x18)
          return v5;
        goto label_10220f114;
      }
    }
    v5 = 1;
    if (v1[0] <= 0x18)
      return 1;
  }
label_10220f114:
  v4 = *v3[0];
  *v3[0] = v4 + -1;
  LORelease();
  if (v4 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v3);
  }
  return v5;
}
