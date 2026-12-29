// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: local_turns::previous_input_tokens_for_model
// Address: 0x1015d86c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

bool __RNvCsaMBZRxWanwt_11local_turns31previous_input_tokens_for_model(long *a0,unsigned long a1) // return-dupe x3
{
  unsigned long *v1; // stack - 0x50 | x21
  unsigned long **v2; // stack - 0x80 | w8 | x8
  unsigned long v3; // stack - 0x68 | w3 | w8 | x21
  unsigned long *v4; // stack - 0x50 | x21 | x8
  long *v5 [2]; // stack - 0x78 | x8
  long *v6; // stack - 0x48 | x0 | x20 | x8
  long *v7; // stack - 0x60 | x22 | x8
  char v8; // stack - 0x31
  bool v9; // tmpzr | w22 | zr
  long v10; // tmp_ldxn | x8
  void *v11; // x0
  long *v12; // stack - 0x48 | stack - 0x60 | x0 | x20 | x22
  unsigned long v13; // stack - 0x68 | x21 | x9
  unsigned long v14; // stack - 0x58 | x2
  unsigned long v15; // stack - 0x40 | x2
  
  if (*a0 == -1)
    return 0;
  __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel11provider_id(&v2,a1);
  v3 = 0;
  v7 = (long *)0x1;
  v15 = 0x60000020;
  v4 = &v3;
  v14 = 0;
  v6 = (long *)0x1095a70e8;
  if (__RNvXsb_Cs275vtTs9oZI_19language_model_coreNtB5_23LanguageModelProviderIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v2,&v4)) // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrorDeltaPromptTooLargetokensInvalidEncryptedContentAuthenticationPermissionContentPolicyPaymentRequiredRateLimitOverloadedInvalidRequestTimeoutInternalServerOther",0x37,&v8,0x1095a6b28,0x1095a7118);
  else {
    v12 = v7;
    v13 = v3;
    if ((a0[5] != v14) || (v11 = (void *)a0[4], memcmp(v11,v7,v14))) {
      if (v13)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v13,1);
      if (0x19 <= (unsigned char)v2) {
        v10 = *v5[0];
        *v5[0] = v10 + -1;
        LORelease();
        if (v10 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5);
          return 0;
        }
        return 0;
      }
      return 0;
    }
    if (v13)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v13,1);
    if (0x19 <= (unsigned char)v2) {
      v10 = *v5[0];
      *v5[0] = v10 + -1;
      LORelease();
      if (v10 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5);
      }
    }
    __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel2id(&v3,a1);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
    if (v12) {
      v4 = (unsigned long *)0x80;
      v6 = v12;
      v15 = 0;
      v2 = &v4;
      v10 = (v3 & 0xff) - 0x17;
      if ((unsigned char)v3 <= 0x17)
        v10 = 0;
      if (v10) { // branch-flip
        if (v10 != 1) { // branch-flip
          __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECsaMBZRxWanwt_11local_turns(&v2);
          v1 = v4;
          v12 = v6;
        }
        else {
          __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECsaMBZRxWanwt_11local_turns(&v2);
          v1 = v4;
          v12 = v6;
        }
      }
      else {
        __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECsaMBZRxWanwt_11local_turns(&v2);
        v1 = v4;
        v12 = v6;
      }
      v4 = v1;
      v6 = v12;
      if (v1 != (unsigned long *)0xffffffffffffffff) { // branch-flip
        if (a0[2] != v15) // branch-flip
          v9 = 1;
        else {
          v11 = (void *)a0[1];
          v9 = memcmp(v11,v12,v15) != 0;
        }
        if (v1)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v1,1);
      }
      else {
        if (*v12 != 1) { // branch-flip
          if ((!*v12) && (v12[2]))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[1],v12[2],1);
        }
        else {
          v13 = v12[1] & 3;
          if ((2 <= v13 - 2) && (v13)) {
            v6 = (long *)(v12[1] - 1);
            v4 = (unsigned long *)0xffffffffffffff03;
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v6);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x28,8);
        v9 = 1;
      }
      if (0x19 <= (unsigned char)v3) {
        v10 = *v7;
        *v7 = v10 + -1;
        LORelease();
        if (v10 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&v7);
        }
      }
      if (!v9)
        return a0[0x18] + a0[0x1a] + a0[0x19] + a0[0x1b] != 0;
      return 0;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
