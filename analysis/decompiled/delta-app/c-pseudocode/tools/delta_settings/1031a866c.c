// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::delta_settings::parse_setting_import
// Address: 0x1031a866c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsjRfj4QlNGuc_5tools14delta_settings20parse_setting_import(struct_127 *a0,long *a1,long *a2,void *a3,unsigned long a4,unsigned long a5,unsigned long a6) // return-dupe
{
  long v1; // x22
  void *v2; // x23
  long v3; // x24
  long *v4; // stack - 0x90 | stack - 0xb8 | x25
  long *v5; // stack - 0x88 | x19
  long *v6; // stack - 0x88 | stack - 0x90 | stack - 0xb8 | x0 | x19 | x25 | x26
  long v7 [2]; // stack - 0xa8 | x8
  void *v8; // x0 | x2 | x23 | x24 | x25
  char v9; // w8
  long v10; // x20
  long *v11; // stack - 0x78 | stack - 0x80 | x2 | x20 | x24 | x25 | x28
  unsigned long v12; // x1 | x20 | x21
  unsigned long *v13; // x21
  unsigned long v14; // x24
  long v15; // x26
  unsigned long v16; // x27
  long *v17; // stack - 0x80 | x28 | x8
  unsigned __int128 v18; // x1:x0
  long v19; // stack - 0x98 | x8
  long *v20; // d0 | ram 0x106fed5e0 | stack - 0x78 | stack - 0x88 | x1 | x19 | x27
  long *v21; // q0 | ram 0x106fed5e8 | stack - 0x80 | stack - 0x90 | stack - 0xb8 | x25 | x28
  long *v22; // stack - 0x78 | stack - 0x88 | x1 | x27 | x8
  unsigned long v23; // stack - 0x70
  char v24; // stack - 0x68
  
  __RNvCsiugNVz9J4Up_9redaction12parse_dotenv(&v6,a5,a6);
  v11 = v22;
  v17 = v21;
  v5 = v20;
  v4 = v6;
  if (a2 != (long *)0xc) { // branch-flip
    if (a3) goto label_1031a8768;
    v21 = NULL;
    v24 = 1;
    v23 = 0x2f0000002f;
    v6 = a1;
    v20 = a2;
    v22 = a2;
    __RNvXs0_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_12CharSearcherNtB5_15ReverseSearcher15next_match_back(v7,&v6);
    if (v7[0] == 1) {
      a4 = (long)a2 - v19;
label_1031a8870:
      v8 = &((char *)a1)[v19];
      if (a4) goto label_1031a876c;
    }
label_1031a8874:
    v9 = 7;
label_1031a887c:
    a0->field_0x8[0] = v9;
    a0->field_0x0 = 0xffffffffffffffff;
  }
  else {
    if (*a1 == 0x7372656e6e75722f && *(int *)&a1[1] == 0x766e652f) {
      v9 = 9;
      if (((!a3) && (!((unsigned long)v22 & 1))) && (v21)) {
        v6 = v20;
        v22 = &v20[(long)v21 * 6];
        v21 = v4;
        __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1q_EE9from_iterINtNtNtB2e_8adapters3map3MapINtNtNtBS_3vec9into_iter8IntoIterTBO_BO_EENCNvNtCsjRfj4QlNGuc_5tools14delta_settings20parse_setting_import0EEB4F_(a0,&v6);
        return;
      }
      goto label_1031a887c;
    }
    if (!a3) {
      v20 = dat_106fed5e0;
      v21 = dat_106fed5e8;
      v22 = (long *)0xc;
      v24 = 1;
      v23 = 0x2f0000002f;
      v6 = a1;
      __RNvXs0_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_12CharSearcherNtB5_15ReverseSearcher15next_match_back(v7,&v6);
      if (v7[0] == 1) {
        a4 = 0xc - v19;
        goto label_1031a8870;
      }
      goto label_1031a8874;
    }
label_1031a8768:
    v8 = a3;
    if (!a4) goto label_1031a8874;
label_1031a876c:
    if ((unsigned long)v11 & 1) { // branch-flip
      v11 = v17;
      if (!a3) goto label_1031a88b0;
    }
    else {
      v11 = a3;
      if (v17) {
        v10 = 0;
        v16 = (long)v17 * 0x30;
        do {
          v17 = (long *)((long)v5 + v10);
          v1 = *v17;
          v2 = (void *)v17[1];
          v3 = v17[3];
          v15 = v17[4];
          if ((v17[2] != a4) || (memcmp(v2,v8,a4))) {
            if (v1)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
            if (v3)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v3,1);
          }
          else if (v1 != -1) {
            *(char (*)[16])a0->field_0x8 = *(char (*)[16])((long)v5 + v10 + 0x18);
            a0->field_0x18 = *(unsigned long *)((long)v5 + v10 + 0x28);
            if (v1)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
            a0->field_0x0 = 0x8000000000000003;
            if (v16 + -0x30 != v10) {
              v13 = (unsigned long *)((long)v5 + v10 + 0x50);
              v12 = (unsigned long)((v16 - v10) - 0x30U) / 0x30;
              do {
                if (v13[-4])
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[-3],v13[-4],1);
                if (v13[-1])
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v13,v13[-1],1);
                v13 = &v13[6];
                v12 -= 1;
              } while (v12);
            }
            goto label_1031a8a3c;
          }
          v10 += 0x30;
        } while (v16 - v10);
        a0->field_0x8[0] = 9;
        a0->field_0x0 = 0xffffffffffffffff;
        goto label_1031a8a3c;
      }
label_1031a88b0:
      if (!v11) {
        v18 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(a5,a6);
        v12 = SUB168(v18,8);
        if (v12) {
          if (0 <= (long)v12) { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v14 = 1;
            v8 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1);
            if (v8) {
              memcpy(v8,SUB168(v18,0),v12);
              a0->field_0x0 = 0x8000000000000003;
              *(unsigned long *)a0->field_0x8 = v12;
              a0->field_0x10 = v8;
              a0->field_0x18 = v12;
              goto label_1031a8a3c;
            }
          }
          else {
            v14 = 0;
          }
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v14,v12);
        }
      }
    }
    a0->field_0x8[0] = 9;
    a0->field_0x0 = 0xffffffffffffffff;
  }
  if (v17) {
    v11 = &v5[4];
    do {
      if (v11[-4])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[-3],v11[-4],1);
      if (v11[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v11,v11[-1],1);
      v11 = &v11[6];
      v17 = (void *)((long)v17 + -1);
    } while (v17);
  }
label_1031a8a3c:
  if (v4) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,(long)v4 * 0x30,8); // tail-call
    return;
  }
  return;
}
