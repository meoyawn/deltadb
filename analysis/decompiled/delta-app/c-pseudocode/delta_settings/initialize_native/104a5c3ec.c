// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::initialize_native
// Address: 0x104a5c3ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings17initialize_native(long *a0,long *a1,void *a2) // return-dupe x2
{
  unsigned long v1; // x14
  unsigned long v2; // tmp
  char v3 [16]; // q2 | q4 | ram 0x106fe71c0 | stack - 0x840
  unsigned long *******v4; // stack - 0x300 | x25
  void *v5; // stack - 0x2f8 | x24
  long v6; // stack - 0x830 | x8
  long v7; // stack - 0x598 | x25
  long v8; // stack - 0x308 | x25 | x26
  unsigned long *******v9; // stack - 0x300 | stack - 0x78 | stack - 0x828 | x25 | x8
  unsigned long *******v10; // d0 | stack - 0x300 | stack - 0x70 | x8
  char v11 [648]; // stack - 0x590
  char (*v12)[16]; // x0 | x22
  long v13; // stack - 0x308 | stack - 0x598 | x1 | x25 | x26 | x8
  unsigned long v14; // x9
  long v15; // x1 | x10
  unsigned long v16; // x13
  long v17; // x15
  char v18; // stack - 0x59f | w23
  char (*v19)[16]; // x24
  unsigned __int128 v20; // q0
  char v21 [16]; // d2 | q2
  unsigned long *******v22; // stack - 0x828 | x8
  char v23; // stack - 0x5a0 | w8
  char v24; // stack - 0x59f | w23
  unsigned long *******v25; // d0 | stack - 0x300 | x0 | x23 | x25
  void *v26; // d1 | q0 | ram 0x1085f5420 | stack - 0x2f8 | x24
  unsigned long v27; // q1 | ram 0x1085f5428 | stack - 0x2f0
  unsigned long *v28; // stack - 0x2e8 | x0
  unsigned long v29; // d1 | ram 0x106fe70a0 | stack - 0x2e0
  unsigned long v30; // q1 | ram 0x106fe70a8 | stack - 0x2d8
  unsigned long v31; // stack - 0x2d0
  unsigned long v32; // stack - 0x2c8
  unsigned long v33; // stack - 0x2c0
  unsigned long v34; // stack - 0x2b8
  unsigned long v35; // stack - 0x2b0
  unsigned long v36; // stack - 0x2a8
  unsigned long v37; // stack - 0x2a0
  unsigned long v38; // stack - 0x298
  unsigned long v39; // stack - 0x290
  unsigned long v40; // stack - 0x288
  unsigned long v41; // stack - 0x280
  char v42; // stack - 0x278
  unsigned long v43; // stack - 0x270
  unsigned long v44; // stack - 0x268
  unsigned long v45; // stack - 0x260
  unsigned long v46; // stack - 0x258
  char v47 [16]; // q2 | q4 | ram 0x106fe71c0 | stack - 0x248 | stack - 0x840
  unsigned long v48; // stack - 0x228
  unsigned long v49; // stack - 0x210
  unsigned long v50; // stack - 0x1f8
  unsigned long v51; // stack - 0x1c8
  char v52; // stack - 0x1b0
  unsigned long v53; // stack - 0x1a8
  unsigned long v54; // stack - 0x198
  unsigned long v55; // stack - 0x190
  unsigned long v56; // stack - 0x180
  unsigned long v57; // d1 | ram 0x1086b32a8 | stack - 0x178
  unsigned long v58; // stack - 0x170
  unsigned long v59; // stack - 0x160
  unsigned int v60; // stack - 0x158
  unsigned short v61; // stack - 0x150
  char v62; // stack - 0x14e
  unsigned int v63; // stack - 0x14c
  unsigned long v64; // stack - 0x148
  char v65 [16]; // q1 | ram 0x1086b3290 | stack - 0x140
  unsigned short v66; // stack - 0x130
  unsigned long v67; // stack - 0x128
  unsigned long v68; // stack - 0x120
  char v69 [16]; // q2 | q4 | ram 0x106fe71c0 | stack - 0x118 | stack - 0x840
  unsigned long v70; // stack - 0xf8
  unsigned long v71; // stack - 0xe0
  unsigned long v72; // stack - 0xc8
  unsigned long v73; // stack - 0xb8
  unsigned long v74; // stack - 0xb0
  unsigned long v75; // stack - 0xa0
  unsigned int v76; // s0 | stack - 0x98
  unsigned short v77; // stack - 0x94
  char v78; // stack - 0x92
  char v79; // stack - 0x90
  void *v80; // q0 | stack - 0x2f8 | stack - 0x68
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v12 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8);
  v3 = dat_106fe71c0;
  if (v12) { // branch-flip
    *v12 = dat_106fe71c0;
    if (((long *)a2)[0x81]) {
      v13 = 0;
      v14 = ((unsigned long *)a2)[0x7f];
      v15 = ((long *)a2)[0x7e];
      v20 = ZEXT816(0x6363636363636363);
      v16 = v14 & 0xc71ac4e68ddd59f2;
      *(unsigned long *)v21 = *(unsigned long *)(v15 + v16);
      *(unsigned long *)&v21[8] = 0;
      v1 = CONCAT17(-((char)(*(unsigned long *)v21 >> 0x38) == SUB161(v20,7)),CONCAT16(-((char)(*(unsigned long *)v21 >> 0x30) == SUB161(v20,6)),CONCAT15(-((char)(*(unsigned long *)v21 >> 0x28) == SUB161(v20,5)),CONCAT14(-((char)(*(unsigned long *)v21 >> 0x20) == SUB161(v20,4)),CONCAT13(-((char)(*(unsigned long *)v21 >> 0x18) == SUB161(v20,3)),CONCAT12(-((char)(*(unsigned long *)v21 >> 0x10) == SUB161(v20,2)),CONCAT11(-((char)(*(unsigned long *)v21 >> 8) == SUB161(v20,1)),-((char)*(unsigned long *)v21 == SUB161(v20,0))))))))) & 0x8080808080808080;
label_104a5c490:
      if (v1) {
        v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
        v17 = v15 + (v16 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v14) * -0x20;
        if (*(long *)(v17 + -0x18) == -0x38e53b197222a60e && *(long *)(v17 + -0x20) == -0x2d620ed814110a65) {
          *(char *)&a0[3] = 3;
          *a0 = -1;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x20,8);
          v13 = *a1;
          if (!v13)
            return;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],v13,1); // return-dupe
          return;
        }
        v1 = v1 - 1 & v1;
        goto label_104a5c490;
      }
      if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v21,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v21,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v21,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v21,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v21,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v21,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v21,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v21,0) == '\xff')))))))),1) & 1)) {
        v13 += 8;
        v16 = v16 + v13 & v14;
        *(unsigned long *)v21 = *(unsigned long *)(v15 + v16);
        *(unsigned long *)&v21[8] = 0;
        v1 = CONCAT17(-((char)(*(unsigned long *)v21 >> 0x38) == SUB161(v20,7)),CONCAT16(-((char)(*(unsigned long *)v21 >> 0x30) == SUB161(v20,6)),CONCAT15(-((char)(*(unsigned long *)v21 >> 0x28) == SUB161(v20,5)),CONCAT14(-((char)(*(unsigned long *)v21 >> 0x20) == SUB161(v20,4)),CONCAT13(-((char)(*(unsigned long *)v21 >> 0x18) == SUB161(v20,3)),CONCAT12(-((char)(*(unsigned long *)v21 >> 0x10) == SUB161(v20,2)),CONCAT11(-((char)(*(unsigned long *)v21 >> 8) == SUB161(v20,1)),-((char)*(unsigned long *)v21 == SUB161(v20,0))))))))) & 0x8080808080808080;
        goto label_104a5c490;
      }
    }
    __RNvXsB_Cse8sEpx4w0MC_14delta_settingsNtB5_21MemorySettingsStorageNtB5_20LocalSettingsStorage4load(&v6,v12);
    if (v6 != -1) {
      memcpy(&v7,&v6,0x290);
      if (v23 != '\x01') { // branch-flip
label_104a5c7bc:
        v13 = -1;
      }
      else {
        if (*(long *)*v12) goto label_104a5c83c;
        __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(&v8,&v7);
        v4 = v25;
        v13 = v8;
        if (v8 != -1) { // branch-flip
          v5 = v26;
          v15 = *(long *)&(*v12)[8];
          if ((v15 != -1) && (v15))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v12[1],v15,1);
          *(unsigned long ********)v12[1] = v4;
          *(void **)&v12[1][8] = v5;
          *(unsigned long *)*v12 = 0;
          *(long *)&(*v12)[8] = v13;
          v13 = -1;
        }
        else {
          *(unsigned long *)*v12 = 0;
          if (!v25) goto label_104a5c7bc;
          v9 = v25;
          v10 = (unsigned long *******)&v9;
          v80 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x1086b3adc,&v10);
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v9);
          v10 = v25;
          v80 = v26;
          v13 = v8;
        }
      }
      memcpy(&v8,&v6,0x290);
      v19 = (char (*)[16])&v10;
      v18 = v24;
label_104a5c7d4:
      __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document18initialize_storage(v12,0x109875388,&v8,a2);
      *(char *)&a0[3] = v18;
      *a0 = v13;
      *(char (*)[16])&a0[1] = *v19;
      v13 = *a1;
      if (!v13)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],v13,1);
      return;
    }
    v9 = v22;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v25 = (unsigned long *******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf,1);
    if (v25) {
      *v25 = (unsigned long ******)CONCAT17(s_1086b43d6[0x620],s_1086b43d6._1561_7_);
      *(unsigned long *)((long)v25 + 7) = CONCAT71(s_1086b43d6._1569_7_,s_1086b43d6[0x620]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v28 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe,1);
      if (!v28) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xe); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v28 = CONCAT26(*(unsigned short *)&s_1086b4be3[0x43],s_1086b4be3._61_6_);
      *(unsigned long *)((long)v28 + 6) = CONCAT62(s_1086b4be3._69_6_,*(unsigned short *)&s_1086b4be3[0x43]);
      v32 = 0;
      v33 = 0;
      v35 = 0;
      v36 = 0;
      v38 = 0;
      v39 = 0;
      v45 = 0;
      v46 = 0;
      v8 = 0xf;
      v26 = dat_1085f5420;
      v27 = dat_1085f5428;
      v29 = dat_106fe70a0;
      v30 = dat_106fe70a8;
      v31 = 8;
      v34 = 8;
      v37 = 8;
      v40 = 8;
      v41 = 0;
      v42 = 0;
      v43 = 0;
      v44 = 8;
      memcpy(&v47,&v3,0x10);
      v48 = 0xffffffffffffffff;
      v49 = 0xffffffffffffffff;
      v50 = 0xffffffffffffffff;
      v51 = 0xffffffffffffffff;
      v52 = 1;
      v53 = 0;
      v56 = 0;
      v54 = 0;
      v55 = 0;
      v57 = dat_1086b32a8;
      v58 = 0;
      v59 = 0;
      v60 = 0;
      v61 = 0;
      v62 = 0;
      v63 = 0x10;
      v64 = 0xf0000000f;
      memcpy(&v65,&dat_1086b3290,0x10);
      v66 = 1;
      v67 = 0;
      v68 = 8;
      memcpy(&v69,&v3,0x10);
      v70 = 0xffffffffffffffff;
      v71 = 0xffffffffffffffff;
      v72 = 0;
      v75 = 0;
      v73 = 0;
      v74 = 0;
      v76 = (unsigned int)dat_107397d18;
      v77 = 0x101;
      v78 = 0;
      v79 = 0xff;
      v10 = (unsigned long *******)&v9;
      v80 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v7,0x1086b3b61,&v10);
      v19 = (char (*)[16])v11;
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v9);
      v18 = 2;
      v13 = v7;
      goto label_104a5c7d4;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
label_104a5c83c:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098754c0);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xf);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xe);
}
