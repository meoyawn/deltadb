// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::write_state_changes
// Address: 0x102f2d5c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long * __RNvCs22YO9kUvf1T_14worktree_mount19write_state_changes(unsigned long a0,void *a1,struct_137 *a2,struct_137 *a3) // return-dupe
{
  unsigned int v1; // w8
  int v2; // tmp
  unsigned long v3; // q0 | ram 0x106fe7208 | stack - 0x108 | stack - 0x128
  unsigned long v4; // q0 | ram 0x106fe7208 | stack - 0x128
  long v5; // stack - 0xa8 | stack - 0xe8 | x25
  char v6 [16]; // d0 | q0 | stack - 0x90 | x24 | x8
  char v7 [16]; // d0 | q0 | q1 | ram 0x106fe7200 | ram 0x106fe7208 | stack - 0x108 | stack - 0x110 | stack - 0x128 | stack - 0x130 | stack - 0xa8 | stack - 0xe8 | stack - 0xf0 | x1 | x25 | x8
  long *v8; // stack - 0xa0 | stack - 0xe0 | x0 | x26 | x8
  long *v9; // stack - 0xc0 | x8
  char v10 [9]; // stack - 0x69
  long *v11; // stack - 0x100 | x0 | x1 | x10 | x12 | x21 | x24 | x26 | x27 | x9
  void *v12; // x1
  unsigned long v13; // x2 | x27 | x8
  void *v14; // pc | stack - 0xf8 | x8
  long v15; // d0 | x2 | x22 | x24 | x25 | x8 | x9
  void *v16; // x8
  unsigned long v17; // x8 | x9
  long *v18; // stack - 0xa0 | x0 | x26 | x9
  long *v19; // stack - 0x100 | x10 | x12 | x21 | x26 | x27 | x9
  unsigned char v20; // b0 | d0 | h0 | h1 | s0 | w10
  long *v21; // x0 | x10 | x26
  unsigned long v22; // x10 | x3
  unsigned long v23; // x10 | x11
  unsigned long v24; // x11 | x13
  unsigned long v25; // x12 | x25
  unsigned char v26; // b0 | d0 | h0 | s0 | w13 | w21
  unsigned long v27; // x14
  unsigned long v28; // x22 | x23 | x28
  long *v29; // x20 | x22 | x23 | x26 | x27
  long v30; // x20 | x22 | x25 | x28
  long v31; // d0 | stack - 0xa8 | stack - 0xe8 | x1 | x25 | x28 | x8 | x9
  long v32; // d0 | x1 | x8 | x9
  unsigned long v33; // d0 | d1 | ram 0x106fe7200 | stack - 0x110 | stack - 0x130
  unsigned long v34; // d0 | d1 | ram 0x106fe7200 | stack - 0x130 | stack - 0x98 | stack - 0xd8 | x19
  unsigned char v35; // h1 | s1
  unsigned char v36; // s1
  unsigned char v37; // d1 | s1
  unsigned char v38; // d1
  unsigned char v39; // d1
  unsigned char v40; // d1
  unsigned char v41; // d1
  char v42 [16]; // q0 | ram 0x10776b700 | stack - 0x120 | stack - 0xd8 | x1:x0
  unsigned __int128 v43; // x1:x0
  char v44 [16]; // q0 | ram 0x10776b700 | stack - 0x120 | stack - 0x98 | stack - 0xd8 | x19 | x8
  unsigned long v45; // stack - 0x90 | stack - 0xc8 | x1 | x21 | x8
  unsigned long v46; // stack - 0x80 | stack - 0xb8 | x9
  long *v47; // stack - 0xa0 | x26
  unsigned long v48; // stack - 0x98 | stack - 0xd8 | x19
  unsigned long v49; // stack - 0x80 | x9
  
  v30 = a2->field_0x18;
  v14 = ((void **)a1)[8];
  if (v30) {
    v29 = a2->field_0x0;
    v19 = &v29[1];
    v31 = *v29;
    v28 = CONCAT17(-(0 <= v31),CONCAT16(-('\0' <= (char)((unsigned long)v31 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v31 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v31 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v31 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v31 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v31 >> 8)),-('\0' <= (char)v31)))))))) & 0x8080808080808080;
    do {
      while (!v28) {
        v11 = &v19[1];
        v31 = *v19;
        v29 = &v29[-0x178];
        v28 = CONCAT17(-(0 <= v31),CONCAT16(-('\0' <= (char)((unsigned long)v31 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v31 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v31 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v31 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v31 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v31 >> 8)),-('\0' <= (char)v31)))))))) & 0x8080808080808080;
        v19 = v11;
      }
      v13 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
      v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
      v2 = (unsigned long)LZCOUNT(v13 >> 0x20 | v13 << 0x20) >> 3;
      if (!(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBQ_(a3,&v29[-v2 * 0x2fL + -0x2f]) & 1)) {
        v5 = 0;
        v47 = (long *)0x1;
        v48 = 0;
        v49 = 0x60000020;
        *(unsigned long *)&v6[8] = 0x10967fd68;
        *(unsigned long *)v6 = (unsigned long)&v5;
        v15 = v29[-v2 * 0x2fL + -0x2b];
        v31 = v29[-v2 * 0x2fL + -0x2a];
        if (__RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v15 + 0x10,v31,v6)) {
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrorMountNamespacedirectory_nameAbsPathBufMountRecordKey",0x37,v10,0x10967f9d0,0x10967fd98);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v34 = v48;
        v18 = v47;
        v31 = v5;
        __RNvYNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdNtCscrEF41KkH36_9versioned9Versioned19serialize_versionedCs22YO9kUvf1T_14worktree_mount(v6,&v29[-v2 * 0x2fL + -0x2f]);
        v11 = (long *)*(unsigned long *)&v6[8];
        if (*(unsigned long *)v6 != 0xffffffffffffffff) { // branch-flip
          *(unsigned long *)&v7[8] = v31;
          *(unsigned long *)v7 = 3;
          v8 = v18;
          *(unsigned long *)&v44[8] = 4;
          *(unsigned long *)v44 = v34;
          v45 = *(unsigned long *)v6;
          v9 = (long *)*(unsigned long *)&v6[8];
          v46 = v49;
          v42 = (*v14)(a0,0x107e6a553,0x50,v7,2);
          v11 = SUB168(v42,8);
          if (!(SUB168(v42,0) & 1)) {
            if (3 <= (unsigned long)*(unsigned long *)v7) {
              if ((*(unsigned long *)v7 != 3) && (*(unsigned long *)&v7[8] == -1)) {
                v31 = *v8;
                *v8 = v31 + -1;
                if (!(v31 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v8);
              }
              else if (*(unsigned long *)&v7[8])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,*(unsigned long *)&v7[8],1);
            }
            if (3 <= (unsigned long)*(unsigned long *)&v44[8]) {
              if ((*(unsigned long *)&v44[8] != 3) && (v45 == 0xffffffffffffffff)) {
                v31 = *v9;
                *v9 = v31 + -1;
                if (!(v31 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
              }
              else if (v45)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v45,1);
            }
            goto label_102f2d63c;
          }
          if (3 <= (unsigned long)*(unsigned long *)v7) {
            if ((*(unsigned long *)v7 != 3) && (*(unsigned long *)&v7[8] == -1)) {
              v31 = *v8;
              *v8 = v31 + -1;
              if (!(v31 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v8);
            }
            else if (*(unsigned long *)&v7[8])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,*(unsigned long *)&v7[8],1);
          }
          if (3 <= (unsigned long)*(unsigned long *)&v44[8]) {
            if ((*(unsigned long *)&v44[8] != 3) && (v45 == 0xffffffffffffffff)) {
              v31 = *v9;
              *v9 = v31 + -1;
              if (!(v31 + -1)) {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
                if (v11)
                  return v11;
                goto label_102f2d63c;
              }
            }
            else if (v45)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v45,1);
          }
        }
        else if (v31)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v31,1);
        if (v11)
          return v11;
      }
label_102f2d63c:
      v28 = v28 - 1 & v28;
      v30 -= 1;
    } while (v30);
  }
  v30 = a3->field_0x18;
  if (v30) {
    v29 = a3->field_0x0;
    v19 = &v29[1];
    v31 = *v29;
    v28 = CONCAT17(-(0 <= v31),CONCAT16(-('\0' <= (char)((unsigned long)v31 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v31 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v31 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v31 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v31 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v31 >> 8)),-('\0' <= (char)v31)))))))) & 0x8080808080808080;
    do {
      while (!v28) {
        v11 = &v19[1];
        v31 = *v19;
        v29 = &v29[-0x178];
        v28 = CONCAT17(-(0 <= v31),CONCAT16(-('\0' <= (char)((unsigned long)v31 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v31 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v31 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v31 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v31 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v31 >> 8)),-('\0' <= (char)v31)))))))) & 0x8080808080808080;
        v19 = v11;
      }
      v13 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
      v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
      v2 = (unsigned long)LZCOUNT(v13 >> 0x20 | v13 << 0x20) >> 3;
      v11 = (long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBQ_(a2,&v29[-v2 * 0x2fL + -0x2f]);
      if ((((v11) && (v13 = v11[8], v13 == v29[-v2 * 0x2fL + -0x21])) && (v12 = (void *)v29[-v2 * 0x2fL + -0x22], v16 = (void *)v11[7], !memcmp(v16,v12,v13))) && (v31 = v11[0xb], v31 == v29[-v2 * 0x2fL + -0x1e])) {
        if (v31) {
          v18 = (long *)v29[-v2 * 0x2fL + -0x1f];
          v21 = (long *)v11[10];
          do {
            if ((*v21 != *v18 || v21[1] != v18[1]) || *(int *)&v21[2] != *(int *)&v18[2]) goto label_102f2db0c;
            v18 = (long *)((long)v18 + 0x14);
            v21 = (long *)((long)v21 + 0x14);
            v31 -= 1;
          } while (v31);
        }
        if (v11[0x28] != v29[-v2 * 0x2fL + -1] || v11[0x27] != v29[-v2 * 0x2fL + -2]) goto label_102f2db0c;
        if (v11[0xc] != -1) {
          if (v29[-v2 * 0x2fL + -0x1d] != -1) {
            v31 = v11[0xd];
            v32 = v11[0xe];
            v15 = v29[-v2 * 0x2fL + -0x1c];
            v22 = v29[-v2 * 0x2fL + -0x1b];
            if (__RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v31,v32,v15,v22)) goto label_102f2da00;
          }
          goto label_102f2db0c;
        }
        if (v29[-v2 * 0x2fL + -0x1d] != -1) goto label_102f2db0c;
label_102f2da00:
        if (*(char *)&v11[0x19] != '\x02') {
          if ((*(char *)&v29[-v2 * 0x2fL + -0x10] != '\x02') && (__RNvXs2_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs22YO9kUvf1T_14worktree_mount(&v11[0x18],&v29[-v2 * 0x2fL + -0x11]))) goto label_102f2da3c;
          goto label_102f2db0c;
        }
        if (*(char *)&v29[-v2 * 0x2fL + -0x10] != '\x02') goto label_102f2db0c;
label_102f2da3c:
        v1 = *(unsigned int *)&v29[-v2 * 0x2fL + -0x29];
        if (*v11 == 1) {
          if ((v1 & 1) && (__RNvXsB_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs22YO9kUvf1T_14worktree_mount(&v11[1],&v29[-v2 * 0x2fL + -0x28]))) goto label_102f2da70;
          goto label_102f2db0c;
        }
        if (v1 & 1) goto label_102f2db0c;
label_102f2da70:
        v15 = v11[0x15];
        v31 = v29[-v2 * 0x2fL + -0x14];
        if (v15 == -2) {
          if (v31 == -2) goto label_102f2da88;
          goto label_102f2db0c;
        }
        if ((v31 == -2) || ((v15 != -1) != (v31 != -1))) goto label_102f2db0c;
        if ((v15 != -1) && (v31 != -1)) {
          v31 = v11[0x16];
          v32 = v11[0x17];
          v15 = v29[-v2 * 0x2fL + -0x13];
          v22 = v29[-v2 * 0x2fL + -0x12];
          if (!__RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v31,v32,v15,v22)) goto label_102f2db0c;
        }
label_102f2da88:
        v13 = v11[0xf];
        v17 = v29[-v2 * 0x2fL + -0x1a];
        if ((v13 != 0xffffffffffffffff) && (v17 != 0xffffffffffffffff)) {
          if (!(__RNvXs1_NtCs22YO9kUvf1T_14worktree_mount15directory_mountNtB5_20DirectoryMountRecordNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&v11[0xf],&v29[-v2 * 0x2fL + -0x1a]) & 1)) goto label_102f2db0c;
        }
        else if ((v17 & v13) != 0xffffffffffffffff) goto label_102f2db0c;
      }
      else {
label_102f2db0c:
        if (*(char *)&v29[-v2 * 0x2fL + -0x10] != '\x02') {
          *(unsigned __int128 *)v6 = *(char (*)[16])&v29[-v2 * 0x2fL + -9];
          *(unsigned __int128 *)v7 = *(char (*)[16])&v29[-v2 * 0x2fL + -2];
          v11 = (long *)__RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(a0,a1,v6,v7);
          if (v11)
            return v11;
        }
        v11 = (long *)__RNvCs22YO9kUvf1T_14worktree_mount15write_mount_row(a0,a1,&v29[-v2 * 0x2fL + -0x2f],&v29[-v2 * 0x2fL + -0x29]);
        if (v11)
          return v11;
      }
      v28 = v28 - 1 & v28;
      v30 -= 1;
    } while (v30);
  }
  v4 = dat_106fe7208;
  v34 = dat_106fe7200;
  v19 = a2->field_0x20;
  v30 = a2->field_0x38;
  v29 = a3->field_0x20;
  if (v30) { // branch-flip
    v18 = &v19[1];
    v31 = *v19;
    v28 = CONCAT17(-(0 <= v31),CONCAT16(-('\0' <= (char)((unsigned long)v31 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v31 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v31 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v31 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v31 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v31 >> 8)),-('\0' <= (char)v31)))))))) & 0x8080808080808080;
    v31 = a3->field_0x38;
    v13 = a3->field_0x28;
    v11 = v19;
    v15 = v30;
    do {
      while (!v28) {
        v21 = &v18[1];
        v32 = *v18;
        v11 = &v11[-0x11];
        v28 = CONCAT17(-(0 <= v32),CONCAT16(-('\0' <= (char)((unsigned long)v32 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v32 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v32 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v32 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v32 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v32 >> 8)),-('\0' <= (char)v32)))))))) & 0x8080808080808080;
        v18 = v21;
      }
      v17 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
      v17 = (v17 & 0xffff0000ffff0000) >> 0x10 | (v17 & 0xffff0000ffff) << 0x10;
      v17 = (unsigned long)LZCOUNT(v17 >> 0x20 | v17 << 0x20) >> 3;
      if (v31) {
        v32 = 0;
        v22 = *(long *)((long)v11 + v17 * -0x11 + -0x11);
        v23 = *(unsigned long *)((long)v11 + v17 * -0x11 + -9);
        v25 = (v23 ^ ((unsigned long)(v22 * 0x517cc1b727220a95) >> 0x3b | v22 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v26 = v25 >> 0x39;
        while( true ) {
          v25 &= v13;
          v33 = *(unsigned long *)((long)v29 + v25);
          v20 = (unsigned long)v33 >> 8;
          v35 = (unsigned long)v33 >> 0x10;
          v36 = (unsigned long)v33 >> 0x18;
          v37 = (unsigned long)v33 >> 0x20;
          v38 = (unsigned long)v33 >> 0x28;
          v39 = (unsigned long)v33 >> 0x30;
          v40 = (unsigned long)v33 >> 0x38;
          for (v24 = CONCAT17(-(v40 == v26),CONCAT16(-(v39 == v26),CONCAT15(-(v38 == v26),CONCAT14(-(v37 == v26),CONCAT13(-(v36 == v26),CONCAT12(-(v35 == v26),CONCAT11(-(v20 == v26),-((unsigned char)v33 == v26)))))))) & 0x8080808080808080; v24; v24 = v24 - 1 & v24) {
            v27 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
            v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
            v27 = v25 + ((unsigned long)LZCOUNT(v27 >> 0x20 | v27 << 0x20) >> 3) & v13;
            if (v23 == *(unsigned long *)((long)v29 + v27 * -0x11 + -9) && v22 == *(long *)((long)v29 + v27 * -0x11 + -0x11)) goto label_102f2dd38;
          }
          if (NEON_umaxv(CONCAT17(-(v40 == 0xff),CONCAT16(-(v39 == 0xff),CONCAT15(-(v38 == 0xff),CONCAT14(-(v37 == 0xff),CONCAT13(-(v36 == 0xff),CONCAT12(-(v35 == 0xff),CONCAT11(-(v20 == 0xff),-((unsigned char)v33 == 0xff)))))))),1) & 1) break;
          v32 += 8;
          v25 += v32;
        }
      }
      *(unsigned __int128 *)v6 = *(char (*)[16])((long)v11 + v17 * -0x11 + -0x11);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
      if (!v21) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
      }
      *v21 = *(unsigned long *)v6;
      v21[1] = *(unsigned long *)&v6[8];
      *(unsigned long *)&v7[8] = v4;
      *(unsigned long *)v7 = v34;
      v8 = v21;
      *(unsigned long *)v44 = 0x10;
      v42 = (*v14)(a0,"DELETE FROM app_repository_checkout_preferences WHERE repository_id = ?mount relative path should have a final componentgit dir component should be a valid relative pathallocation directory has a nameallocation name is a valid path componentmount relative path has a leaf componentbumped mount name is a valid path componentJujutsu metadata component should be a valid relative pathgit common dir has no repository parentnamespace hash is a valid path componentcalled `Result::unwrap()` on an `Err` valuemount relative path has no repository namean existing relative path component remains validinternal error: entered unreachable code: replica preparation stops a stale mount slot",0x47,v7,1);
      if (3 <= (unsigned long)*(unsigned long *)v7) {
        if ((*(unsigned long *)v7 != 3) && (*(unsigned long *)&v7[8] == -1)) {
          v32 = *v8;
          *v8 = v32 + -1;
          if (!(v32 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v8);
        }
        else if (*(unsigned long *)&v7[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,*(unsigned long *)&v7[8],1);
      }
      if ((SUB168(v42,0) == 1) && (SUB168(v42,8)))
        return SUB168(v42,8);
label_102f2dd38:
      v28 = v28 - 1 & v28;
      v15 -= 1;
      v33 = dat_106fe7200;
      v3 = dat_106fe7208;
      v42 = dat_10776b700;
    } while (v15);
  }
  else {
    v31 = a3->field_0x38;
    v33 = dat_106fe7200;
    v3 = dat_106fe7208;
    v42 = dat_10776b700;
  }
  if (!v31) {
    dat_106fe7200 = v33;
    dat_106fe7208 = v3;
    dat_10776b700 = v42;
    return NULL;
  }
  dat_10776b700 = v42;
  v13 = a2->field_0x28;
  v11 = &v29[1];
  v15 = *v29;
  v28 = CONCAT17(-(0 <= v15),CONCAT16(-('\0' <= (char)((unsigned long)v15 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v15 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v15 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v15 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v15 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v15 >> 8)),-('\0' <= (char)v15)))))))) & 0x8080808080808080;
  dat_106fe7208 = v3;
  dat_106fe7200 = v33;
  while( true ) {
    while (!v28) {
      v18 = &v11[1];
      v15 = *v11;
      v29 = &v29[-0x11];
      v28 = CONCAT17(-(0 <= v15),CONCAT16(-('\0' <= (char)((unsigned long)v15 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v15 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v15 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v15 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v15 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v15 >> 8)),-('\0' <= (char)v15)))))))) & 0x8080808080808080;
      v11 = v18;
    }
    v17 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
    v17 = (v17 & 0xffff0000ffff0000) >> 0x10 | (v17 & 0xffff0000ffff) << 0x10;
    v17 = (unsigned long)LZCOUNT(v17 >> 0x20 | v17 << 0x20) >> 3;
    v15 = *(long *)((long)v29 + v17 * -0x11 + -0x11);
    v25 = *(unsigned long *)((long)v29 + v17 * -0x11 + -9);
    v26 = ((unsigned char *)v29)[v17 * -0x11 + -1];
    if (v30) {
      v32 = 0;
      v17 = (v25 ^ ((unsigned long)(v15 * 0x517cc1b727220a95) >> 0x3b | v15 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v20 = v17 >> 0x39;
      while( true ) {
        v17 &= v13;
        v34 = *(unsigned long *)((long)v19 + v17);
        v35 = (unsigned long)v34 >> 8;
        v36 = (unsigned long)v34 >> 0x10;
        v37 = (unsigned long)v34 >> 0x18;
        v38 = (unsigned long)v34 >> 0x20;
        v39 = (unsigned long)v34 >> 0x28;
        v40 = (unsigned long)v34 >> 0x30;
        v41 = (unsigned long)v34 >> 0x38;
        for (v23 = CONCAT17(-(v41 == v20),CONCAT16(-(v40 == v20),CONCAT15(-(v39 == v20),CONCAT14(-(v38 == v20),CONCAT13(-(v37 == v20),CONCAT12(-(v36 == v20),CONCAT11(-(v35 == v20),-((unsigned char)v34 == v20)))))))) & 0x8080808080808080; v23; v23 = v23 - 1 & v23) {
          v24 = (v23 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v23 >> 7 & 0xff00ff00ff00ff) << 8;
          v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
          v24 = v17 + ((unsigned long)LZCOUNT(v24 >> 0x20 | v24 << 0x20) >> 3) & v13;
          if (v25 == *(unsigned long *)((long)v19 + v24 * -0x11 + -9) && v15 == *(long *)((long)v19 + v24 * -0x11 + -0x11)) {
            if (((unsigned char *)v19)[v24 * -0x11 + -1] == v26) goto label_102f2ddc4;
            goto label_102f2dec0;
          }
        }
        if (NEON_umaxv(CONCAT17(-(v41 == 0xff),CONCAT16(-(v40 == 0xff),CONCAT15(-(v39 == 0xff),CONCAT14(-(v38 == 0xff),CONCAT13(-(v37 == 0xff),CONCAT12(-(v36 == 0xff),CONCAT11(-(v35 == 0xff),-((unsigned char)v34 == 0xff)))))))),1) & 1) break;
        v32 += 8;
        v17 += v32;
      }
    }
label_102f2dec0:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v18 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
    if (!v18)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
    *v18 = v15;
    v18[1] = v25;
    *(unsigned long *)&v7[8] = v3;
    *(unsigned long *)v7 = v33;
    v8 = v18;
    memcpy(&v44,&v42,0x10);
    v45 = v26;
    v43 = (*v14)(a0,"INSERT OR REPLACE INTO app_repository_checkout_preferences\n         (repository_id, use_existing_checkout)\n         VALUES (?, ?)",0x81,v7,2);
    if (3 <= (unsigned long)*(unsigned long *)v7) {
      if ((*(unsigned long *)v7 != 3) && (*(unsigned long *)&v7[8] == -1)) {
        v15 = *v8;
        *v8 = v15 + -1;
        if (!(v15 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v8);
      }
      else if (*(unsigned long *)&v7[8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,*(unsigned long *)&v7[8],1);
    }
    if (3 <= (unsigned long)*(unsigned long *)&v44[8]) {
      if ((*(unsigned long *)&v44[8] != 3) && (v45 == 0xffffffffffffffff)) {
        v15 = *v9;
        *v9 = v15 + -1;
        if (!(v15 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
      }
      else if (v45)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v45,1);
    }
    if ((SUB168(v43,0) == 1) && (SUB168(v43,8)))
      return SUB168(v43,8);
label_102f2ddc4:
    v28 = v28 - 1 & v28;
    v31 -= 1;
    if (!v31)
      return NULL;
  }
}
