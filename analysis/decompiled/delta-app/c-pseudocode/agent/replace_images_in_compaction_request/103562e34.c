// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::replace_images_in_compaction_request
// Address: 0x103562e34; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvCsdNV5Aq88hmr_5agent36replace_images_in_compaction_request(void *a0)
{
  char v1 [16]; // q0 | ram 0x107eb0f84 | ram 0x107eb0f8c
  char v2 [16]; // q3 | ram 0x107eb0fa4 | ram 0x107eb0fac | x1:x0
  char v3 [16]; // q0 | ram 0x107eb0fb4 | ram 0x107eb0fbc
  char v4 [16]; // q1 | ram 0x107eb0fc4 | ram 0x107eb0fcc
  unsigned long *v5; // x0 | x20 | x22
  char v6 [16]; // q0 | ram 0x107d9c400 | stack - 0x80
  long v7; // tmp_ldxn | x8
  char (*v8)[16]; // x0 | x21
  unsigned long *v9; // x0 | x26
  unsigned long v10; // x1
  long v11; // stack - 0x90 | x8
  long v12; // x8
  long v13; // stack - 0x88 | x9
  unsigned long v14; // x1 | x2 | x8 | x9
  long v15; // x19
  long v16; // x1 | x21
  unsigned long *v17; // x0 | x22
  char (*v18)[16]; // x23
  char (*v19)[16]; // x20 | x23
  char (*v20)[16]; // x23
  long v21; // x24
  long v22; // x25
  unsigned long *v23; // x0 | x26
  
  v6 = dat_107d9c400;
  v13 = ((long *)a0)[5];
  v14 = ((unsigned long *)a0)[6];
  if (v14) { // branch-flip
    v10 = v14 - (*(char *)(v13 + v14 * 0x28 + -7) == '\0');
    if (v14 < v10) {
      __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v10,v14,0x1096ec1d8);
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v17,v16); // return-dupe
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x61); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    v10 = 0;
  }
  v15 = 0;
  if (v10) {
    v11 = v13 + v10 * 0x28;
    do {
      v12 = *(long *)(v13 + 0x10);
      if (v12) {
        v18 = *(char (**)[16])(v13 + 8);
        v19 = v18;
        do {
          v20 = &v19[10];
          v14 = *(unsigned long *)*v19 ^ 0x8000000000000000;
          if (0 <= (long)*(unsigned long *)*v19)
            v14 = 4;
          if (!(1L << (v14 & 0x3f) & 0x57U)) {
            if (v14 != 3) { // branch-flip
              if (*(long *)&v19[1][8]) {
                v22 = *(long *)v19[1];
                v21 = *(long *)&v19[1][8] * 0x18;
                v23 = (unsigned long *)(v22 + 8);
                do {
                  if (*(char *)&v23[-1] != '\xff') {
                    *(unsigned __int128 *)v2 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,0x61);
                    v16 = SUB168(*(unsigned __int128 *)v2,8);
                    v17 = SUB168(*(unsigned __int128 *)v2,0);
                    v5 = v17;
                    if (v16) {
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v5 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v16,v17);
                    }
                    if (!v5) {
                      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v17,v16);
                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x61);
                    }
                    *v5 = 1;
                    v5[1] = 1;
                    v5[2] = dat_107eb0f84;
                    v5[3] = dat_107eb0f8c;
                    *(unsigned long *)&v4[8] = dat_107eb0fcc;
                    *(unsigned long *)v4 = dat_107eb0fc4;
                    *(char (*)[16])&v5[10] = *(unsigned __int128 *)v4;
                    v5[0xc] = dat_107eb0fd4;
                    v5[0xd] = dat_107eb0fdc;
                    *(unsigned long *)&v2[8] = dat_107eb0fac;
                    *(unsigned long *)v2 = dat_107eb0fa4;
                    *(unsigned long *)&v3[8] = dat_107eb0fbc;
                    *(unsigned long *)v3 = dat_107eb0fb4;
                    *(char (*)[16])&v5[6] = *(unsigned __int128 *)v2;
                    *(char (*)[16])&v5[8] = *(unsigned __int128 *)v3;
                    *(char *)&v5[0xe] = 0x5d;
                    *(char (*)[16])&v5[4] = dat_107eb0f94;
                    if (*(unsigned char *)&v23[-1] != 0xff) { // branch-flip
                      if (0x19 <= *(unsigned char *)&v23[-1]) {
                        v7 = *(long *)*v23;
                        *(long *)*v23 = v7 + -1;
                        LORelease();
                        v9 = v23;
                        if (v7 == 1) goto label_103562f8c;
                      }
                    }
                    else {
                      v7 = *(long *)*v23;
                      *(long *)*v23 = v7 + -1;
                      LORelease();
                      if (v7 == 1) {
                        v9 = (unsigned long *)(v22 + 8);
label_103562f8c:
                        DataMemoryBarrier(2,1);
                        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
                      }
                    }
                    *(char *)&v23[-1] = 0xff;
                    v15 += 1;
                    *v23 = (unsigned long)v5;
                    v23[1] = 0x61;
                  }
                  v22 += 0x18;
                  v23 = &v23[3];
                  v21 -= 0x18;
                } while (v21);
              }
            }
            else {
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v8 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x61,1);
              if (!v8) {
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x61);
              }
              v8[6][0] = 0x5d;
              *(unsigned long *)v8[2] = dat_107eb0fa4;
              *(unsigned long *)&v8[2][8] = dat_107eb0fac;
              *(unsigned long *)v8[3] = dat_107eb0fb4;
              *(unsigned long *)&v8[3][8] = dat_107eb0fbc;
              *(unsigned long *)v8[4] = dat_107eb0fc4;
              *(unsigned long *)&v8[4][8] = dat_107eb0fcc;
              *(unsigned long *)v8[5] = dat_107eb0fd4;
              *(unsigned long *)&v8[5][8] = dat_107eb0fdc;
              *(unsigned long *)&v1[8] = dat_107eb0f8c;
              *(unsigned long *)v1 = dat_107eb0f84;
              *v8 = *(unsigned __int128 *)v1;
              v8[1] = dat_107eb0f94;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentECsdNV5Aq88hmr_5agent(v19);
              *v19 = v6;
              v15 += 1;
              *(char (**)[16])v19[1] = v8;
              *(unsigned long *)&v19[1][8] = 0x61;
            }
          }
          v19 = v20;
        } while (v20 != &v18[v12 * 10]);
      }
      v13 += 0x28;
    } while (v13 != v11);
  }
  return v15;
}
