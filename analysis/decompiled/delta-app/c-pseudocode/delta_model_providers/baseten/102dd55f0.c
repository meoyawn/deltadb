// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_model_providers::baseten::session_affinity_headers
// Address: 0x102dd55f0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten24session_affinity_headers(unsigned char *a0,long a1)
{
  unsigned char v1; // w10
  char v2 [16]; // stack - 0xd0
  char v3 [16]; // q3 | stack - 0x80 | stack - 0xd0
  char v4; // stack - 0x31
  char v5 [16]; // q1 | stack - 0x60
  char (*v6)[16]; // stack - 0xc8 | x0 | x19
  long v7; // ram 0x1099fcbc0 | tmp_ldxn | x1 | x20 | x8
  unsigned char *v8; // x9
  unsigned char *v9; // x0 | x21 | x9
  unsigned long v10; // stack - 0xb8
  char v11 [16]; // q1 | stack - 0x60 | stack - 0xb0
  char v12 [16]; // q0 | stack - 0x50 | stack - 0xa0
  long v13; // stack - 0x90 | x8
  char v14 [16]; // q2 | stack - 0x70 | stack - 0xc0
  char v15 [16]; // q0 | stack - 0x50
  char v16; // stack - 0x40
  undefined7 v17; // stack - 0x3f
  char v19 [16]; // stack - 0xc0
  
  v7 = dat_1099fcbc0;
  if (a0) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
    if (v6) {
      __RNvMs_NtNtCsfEQ4U5E6tFz_4http6header4nameNtB4_10HeaderName11from_static(v3,"x-session-affinitya hexadecimal session affinity is a valid HTTP header valuegpt-6.1-solgpt-5.6-lunagpt-5.6-terragpt-5.5gpt-5.4gpt-5.4-miniDelta couldn\'t prepare this request for OpenAI.unknowndelta_model_providers::open_aiapi.openai.com",0x12);
      if (a1) {
        v7 = a1;
        v9 = a0;
        do {
          v8 = &v9[1];
          v1 = *v9;
          if (0x1f < v1) {
            if (v1 != 0x7f) goto label_102dd5654;
label_102dd5670:
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a hexadecimal session affinity is a valid HTTP header valuegpt-6.1-solgpt-5.6-lunagpt-5.6-terragpt-5.5gpt-5.4gpt-5.4-miniDelta couldn\'t prepare this request for OpenAI.unknowndelta_model_providers::open_aiapi.openai.com",0x3b,&v4,0x109673f78,0x1096741d8);
            break;
          }
          if (v1 != 9) goto label_102dd5670;
label_102dd5654:
          v7 -= 1;
          v9 = v8;
        } while (v7);
      }
      __RNvMNtCs4z3ic4TTpvl_5bytes5bytesNtB2_5Bytes15copy_from_slice(v5,a0,a1);
      v16 = 0;
      memcpy(&v11,&v5,0x10);
      memcpy(&v12,&v15,0x10);
      v13 = (unsigned long)v17 << 8;
      v6[2] = *(unsigned __int128 *)v5;
      v6[3] = *(unsigned __int128 *)v15;
      *(long *)v6[4] = v13;
      *v6 = *(unsigned __int128 *)v3;
      v6[1] = *(unsigned __int128 *)v14;
      v2 = CONCAT88(v6,1);
      v10 = SUB168(*(unsigned __int128 *)v14,8);
      v19 = CONCAT88(v10,1);
      __RNvMs_Cscl3pExGUeai_11http_clientNtB4_13CustomHeaders3new(&v2);
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
  }
  else {
    dat_1099fcbc0 += 1;
    if (0 <= v7)
      return;
  }
  (*(void *)SoftwareBreakpoint(1,0x102dd5730))(); // jump-as-call
  return;
}
