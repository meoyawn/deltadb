// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::worktree_declarations::thread_worktree_declarations_for_threads::<&alloc::vec::Vec<thread::Thread>>
// Address: 0x1002f7f48; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvNtCs5yj3heXl1W2_12delta_common21worktree_declarations40thread_worktree_declarations_for_threadsRINtNtCshxvaOLs88l5_5alloc3vec3VecNtCsd3o7nXBhynO_6thread6ThreadEECs8hsSsqM5tuH_9delta_app(long *a0,void *a1) // return-dupe x2
{
  long *v1; // tmp
  char (*v2)[16]; // x8
  char (*v3)[16]; // tmp
  long v4; // x22
  long v5; // x28
  char v6; // stack - 0x130 | w9
  long *v7; // stack - 0x1d8 | x19 | x21
  long v8; // x21
  long v9; // x20
  long v10; // stack - 0x138 | stack - 0x1e0 | x22
  long v11; // stack - 0x138 | stack - 0x1e0 | x22 | x8
  long v12; // stack - 0x88 | x1 | x8
  char v13 [16]; // q0 | stack - 0xc0
  long v14; // stack - 0x88 | stack - 0xa0 | x1 | x8
  long v15; // d0 | stack - 0x1c8 | x8
  unsigned long v16; // x19 | x20 | x25 | x8
  long v17; // stack - 0x1b8 | x0 | x20 | x24 | x8
  long *v18; // x9
  long *v19; // stack - 0x1d0 | x10 | x19 | x8
  long *v20; // stack - 0x1d8 | x19 | x20 | x21 | x23
  unsigned long *v21; // x20
  long v22; // stack - 0x1b8 | stack - 0x1f0 | x19 | x23
  long *v23; // x20 | x23
  long v24; // stack - 0x1f8 | x24
  long v25; // q0 | stack - 0x1c0 | x8 | x9
  long v26; // stack - 0x1b8 | x19 | x24 | x8
  unsigned long v27; // d0 | stack - 0x1b0
  unsigned long v28; // q0 | stack - 0x1a8
  unsigned long v29; // d1 | stack - 0x1a0
  unsigned long v30; // q1 | stack - 0x198
  char v31 [16]; // q0 | q1 | stack - 0x10f | stack - 0x190
  unsigned long v32; // d0 | d1 | stack - 0x180 | stack - 0xff
  unsigned long v33; // q0 | q1 | stack - 0x178 | stack - 0xf7
  unsigned long v34; // d0 | d1 | stack - 0x170 | stack - 0xef
  unsigned long v35; // q0 | q1 | stack - 0x168 | stack - 0xe7
  unsigned long v36; // d0 | d1 | stack - 0x160 | stack - 0xdf
  undefined7 v37; // stack - 0x158 | stack - 0xd7
  char v38; // stack - 0x151 | stack - 0xd0
  undefined7 v39; // stack - 0x150 | stack - 0xcf
  char v40; // stack - 0x149
  undefined7 v41; // stack - 0x148
  char v42; // stack - 0x141
  undefined7 v43; // stack - 0x140
  char v44; // stack - 0x130 | w9
  undefined7 v45; // stack - 0x12f
  long v46; // stack - 0x128 | x9
  char v47; // stack - 0x120
  undefined7 v48; // stack - 0x11f
  long v49; // stack - 0x118 | x8
  char v50; // stack - 0x110
  undefined7 v51; // stack - 0x10f
  unsigned long v52; // stack - 0x108 | x2
  char v53; // stack - 0x100
  undefined7 v54; // stack - 0xff
  char v55; // stack - 0xf8
  undefined7 v56; // stack - 0xf7
  char v57; // stack - 0xf0
  undefined7 v58; // stack - 0xef
  char v59; // stack - 0xe8
  undefined7 v60; // stack - 0xe7
  char v61; // stack - 0xe0
  unsigned long v62; // d0 | d1 | stack - 0x160 | stack - 0xdf
  undefined7 v63; // stack - 0x158 | stack - 0xd7
  char v64; // stack - 0x151 | stack - 0xd0
  undefined7 v65; // stack - 0x150 | stack - 0xcf
  unsigned long v66; // q0 | stack - 0xc8 | x8
  char v67 [16]; // q1 | stack - 0xb0
  long v68; // stack - 0x80 | stack - 0x98 | x0 | x8
  unsigned long v69; // stack - 0x78 | stack - 0x90 | x9
  long v70; // stack - 0x80 | x0 | x8
  unsigned long v71; // stack - 0x78 | x9
  
  v15 = 0;
  v25 = 0x10;
  v26 = 0;
  if (((long *)a1)[2]) {
    v22 = ((long *)a1)[1];
    v24 = v22 + ((long *)a1)[2] * 0x1420;
    do {
      __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread21shared_worktree_stubs(&v11,v22);
      v10 = v11;
      v7 = (long *)CONCAT71(v45,v44);
      if (v11 == -1) {
        *a0 = -1;
        a0[1] = (long)v7;
        v11 = -1;
        v22 = v26;
label_1002f8384:
        v26 = v22;
        if (v22) {
          v21 = (unsigned long *)(v25 + 0x10);
          do {
            if (v21[-2])
              (**(void **)(v21[-2] + 0x20))(v21[1],v21[-1],*v21);
            v21 = &v21[8];
            v22 -= 1;
          } while (v22);
        }
        if (!v15)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v15 << 6,0x10);
        return;
      }
      v16 = v46 * 0x90;
      v19 = &v7[v46 * 0x12];
      v20 = v7; // branch-flip
      if (v46) {
        v23 = &v7[0x18];
        do {
          v16 -= 0x90;
          v4 = *v20;
          v5 = v20[1];
          v1 = &v20[2];
          v6 = *(char *)&v20[3];
          v34 = *(unsigned long *)((long)v20 + 0x59);
          v35 = *(unsigned long *)((long)v20 + 0x61);
          v36 = *(unsigned long *)((long)v20 + 0x69);
          v38 = (char)((unsigned long)*(unsigned long *)((long)v20 + 0x71) >> 0x38);
          v37 = (undefined7)*(unsigned long *)((long)v20 + 0x71);
          v40 = (char)((unsigned long)*(unsigned long *)((long)v20 + 0x79) >> 0x38);
          v39 = (undefined7)*(unsigned long *)((long)v20 + 0x79);
          v41 = (undefined7)*(unsigned long *)((long)v20 + 0x81);
          v18 = &v20[0x11];
          v2 = (char (*)[16])((long)v20 + 0x19);
          v27 = *(unsigned long *)*v2;
          v28 = *(unsigned long *)((long)v20 + 0x21);
          v3 = (char (*)[16])((long)v20 + 0x29);
          v29 = *(unsigned long *)*v3;
          v30 = *(unsigned long *)((long)v20 + 0x31);
          *(unsigned __int128 *)v31 = *(char (*)[16])((long)v20 + 0x39);
          v32 = *(unsigned long *)((long)v20 + 0x49);
          v33 = *(unsigned long *)((long)v20 + 0x51);
          v20 = &v20[0x12];
          v43 = (undefined7)((unsigned long)*v18 >> 8);
          v42 = (char)*v18;
          if (v6 == '\x02') goto label_1002f8190;
          v66 = CONCAT71(v41,v40);
          v65 = v39;
          v59 = (char)((unsigned long)v34 >> 0x38);
          v58 = (undefined7)v34;
          v61 = (char)((unsigned long)v35 >> 0x38);
          v60 = (undefined7)v35;
          v55 = (char)((unsigned long)v32 >> 0x38);
          v54 = (undefined7)v32;
          v57 = (char)((unsigned long)v33 >> 0x38);
          v56 = (undefined7)v33;
          v47 = (char)((unsigned long)v28 >> 0x38);
          v46 = SUB168(*v2,7);
          v45 = (undefined7)v27;
          v50 = (char)((unsigned long)v30 >> 0x38);
          v49 = SUB168(*v3,7);
          v48 = (undefined7)v29;
          v53 = SUB161(*(unsigned __int128 *)v31,0xf);
          v52 = SUB168(*(unsigned __int128 *)v31,7);
          v51 = SUB167(*(unsigned __int128 *)v31,0);
          v8 = CONCAT71(v56,v55);
          v9 = CONCAT71(v58,v57);
          v11 = *v1;
          v44 = v6;
          v62 = v36;
          v63 = v37;
          v64 = v38;
          if (v26) {
            v17 = v26 << 6;
            v18 = (long *)(v25 + 0x30);
            do {
              if ((v18[-1] == v5 && v18[-2] == v4) && (v18[1] == v9 && *v18 == v8)) goto label_1002f80ec;
              v18 = &v18[8];
              v17 -= 0x40;
            } while (v17);
          }
          v12 = 0;
          v70 = 1;
          v71 = 0;
          v17 = __RINvXs_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtCsd3o7nXBhynO_6thread10ThreadDataENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs8hsSsqM5tuH_9delta_app(&v11,&v12);
          if (v17) {
            if (v12)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,v12,1);
            *a0 = -1;
            a0[1] = v17;
label_1002f8274:
            if (2 <= v66)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v60,v59),v66 << 5,8);
            (**(void **)(v49 + 0x20))(CONCAT71(v54,v53),CONCAT71(v51,v50),v52);
            if (v19 != v20) {
              v16 /= 0x90;
              do {
                if (2 <= (unsigned long)v23[10])
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23[6],v23[10] << 5,8);
                v20 = &v23[0x12];
                (**(void **)(*v23 + 0x20))(v23[3],v23[1],v23[2]);
                v16 -= 1;
                v23 = v20;
              } while (v16);
            }
            v22 = v26;
            if (v10) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v10 * 0x90,0x10);
              v22 = v26;
            }
            goto label_1002f8384;
          }
          if (v12 == -1) {
            *a0 = -1;
            a0[1] = v70;
            goto label_1002f8274;
          }
          v14 = v12;
          v68 = v70;
          v69 = v71;
          __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(v13,&v14);
          v17 = v26;
          if (v26 == v15)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCshvfOvuTnwyl_21delta_remote_protocol14ThreadWorktreeE8grow_oneCs5yj3heXl1W2_12delta_common(&v15);
          v2 = (char (*)[16])(v25 + v17 * 0x40);
          *v2 = *(unsigned __int128 *)v13;
          v2[1] = *(unsigned __int128 *)v67;
          *(long *)v2[2] = v4;
          *(long *)&v2[2][8] = v5;
          *(long *)v2[3] = v8;
          *(long *)&v2[3][8] = v9;
          v26 = v17 + 1;
label_1002f80ec:
          if (2 <= v66)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v60,v59),v66 << 5,8);
          (**(void **)(v49 + 0x20))(CONCAT71(v54,v53),CONCAT71(v51,v50),v52);
          v23 = &v23[0x12];
        } while (v20 != v19);
      }
      else {
label_1002f8190:
        if ((long)v19 - (long)v20) {
          v16 = (unsigned long)((long)v19 - (long)v20) / 0x90;
          v20 = &v20[8];
          do {
            if (2 <= (unsigned long)v20[8])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20[4],v20[8] << 5,8);
            v19 = &v20[0x12];
            (**(void **)(v20[-2] + 0x20))(v20[1],v20[-1],*v20);
            v16 -= 1;
            v20 = v19;
          } while (v16);
        }
      }
      if (v10)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v10 * 0x90,0x10);
      v22 += 0x1420;
    } while (v22 != v24);
  }
  *a0 = v15;
  a0[1] = v25;
  a0[2] = v26;
  return;
}
