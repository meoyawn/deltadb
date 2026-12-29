// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::prompt_cache::PromptCacheFingerprint>::new
// Address: 0x1021f76bc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_NtCs9gzNNEMJy83_12delta_runner12prompt_cacheNtB5_22PromptCacheFingerprint3new(char (*a0)[16],unsigned long *a1,void *a2,unsigned long a3,void *a4,unsigned long a5,void *a6,unsigned long a7) // return-dupe x2
{
  unsigned long v1; // stack - 0x1c0 | x11 | x8
  unsigned long v2; // x2
  char v3; // w1
  char v4 [16]; // b2 | b3 | d2 | d3 | h2 | h3 | s2 | s3
  unsigned long v5; // d2
  char v6 [16]; // b16 | d16 | h16 | q16 | s16
  char v7 [16]; // q0 | stack - 0x128
  char v8 [16]; // q0 | q17 | q3 | q5 | stack - 0x140 | stack - 0x80 | stack - 0xa8 | x1:x0
  char v9 [16]; // d1 | q0 | q1 | stack - 0x138 | stack - 0x140 | stack - 0x198 | stack - 0x1a0 | stack - 0x90 | stack - 0x97 | stack - 0x98 | w26 | x0 | x1 | x13 | x22 | x23 | x8 | x9
  long v10; // stack - 0x158 | x1
  char v11; // stack - 0x98 | w8
  long v12; // stack - 0xc8 | x1
  unsigned long v13; // stack - 0x108 | x22 | x24 | x8
  long v14; // d0 | stack - 0xc8 | stack - 0xf0 | x1 | x21
  bool v15; // cy | tmpcy
  void *v16; // stack - 0x178 | x0 | x11 | x25
  void *v17; // x0
  struct_12 *v18; // x0 | x21
  unsigned long v19; // stack - 0x100 | stack - 0x108 | stack - 0x1d8 | x0 | x22 | x24 | x27 | x8
  unsigned long *v20; // x0 | x21 | x23 | x24 | x25
  long v21; // stack - 0x138 | stack - 0x1a0 | x1 | x10 | x23 | x8
  unsigned long v22; // stack - 0x1c8 | x1 | x17 | x7 | x8 | x9
  void *v23; // stack - 0x150 | stack - 0x168 | x0 | x23 | x3 | x8
  long v24; // x19 | x4
  void *v25; // x26 | x5
  unsigned long v26; // stack - 0x160 | stack - 0xf8 | x11 | x13 | x21 | x25 | x28 | x6 | x8
  char (*v27)[16]; // x8
  unsigned long *v28; // x0 | x15 | x27 | x8
  long *v29; // x8
  long *v30; // x8 | x9
  unsigned long v31; // x8
  long v32; // d0 | stack - 0x140 | stack - 0x198 | x0 | x1 | x10 | x13 | x22 | x8 | x9
  unsigned long v33; // stack - 0x100 | stack - 0x108 | x0 | x10 | x22 | x24 | x27 | x8
  unsigned char *v34; // x10
  unsigned char *v35; // x10
  unsigned long v36; // stack - 0x160 | x10 | x11 | x12 | x13 | x25 | x28 | x6 | x8
  char *v37; // x17
  char *v38; // x17
  unsigned long v39; // stack - 0x108 | x21 | x22 | x24 | x27 | x8
  unsigned long *v40; // x22
  unsigned long *v41; // x0 | x23 | x24 | x25
  unsigned long v42; // stack - 0x1b8 | x11 | x21 | x24 | x26 | x9
  unsigned long v43; // x1 | x22 | x24
  long v44; // d0 | stack - 0x140 | stack - 0x198 | stack - 0x90 | stack - 0xf0 | x0 | x1 | x10 | x12 | x13 | x21 | x22 | x23 | x25
  unsigned long *v45; // x15 | x27 | x8
  unsigned long *v46; // x27 | x8
  unsigned long v47; // stack - 0x148 | stack - 0xf8 | x22 | x24 | x28
  char v48 [16]; // d0 | q0 | stack - 0x140
  long v49; // d0 | q0 | stack - 0x90 | x0 | x11 | x12 | x21 | x22 | x27
  long v50; // d1 | q0 | stack - 0x90 | x11 | x22 | x27
  char v51 [16]; // d1 | q1
  char v52 [16]; // d1 | q1
  long v53; // q0 | q1 | q2
  char v54; // b2 | stack - 0x1a4 | w16 | w9
  char v55; // h2 | stack - 0x1a8 | w0 | w9
  char v56; // s2 | stack - 0x1ac | w1 | w8
  char v57; // b2 | s2 | stack - 0x140 | w10 | w26
  char v58; // d2 | h2
  char v59; // d2 | s2
  char v60; // d2
  char v61; // d2 | s2
  char v62; // d2
  char v63; // d2
  char v64; // d2
  long v65; // d3 | q2
  long v66; // d3 | q3
  long v67; // d4 | q3
  unsigned long v68; // d2 | q4
  char v69 [16]; // b5 | d5 | h5 | q5 | s5
  char v70 [16]; // b6 | d6 | h6 | q6 | s6
  char v71 [16]; // b7 | d7 | h7 | q7 | s7
  long *v72; // stack - 0x130 | stack - 0x1d0 | x17 | x8
  void *v73; // stack - 0x150 | stack - 0x168 | stack - 0x190 | x0 | x14 | x23 | x8
  void *v74; // stack - 0x188 | x0 | x13
  long v75; // stack - 0x140 | stack - 0x158 | stack - 0x170 | x1 | x11 | x21 | x9
  void *v76; // stack - 0x150 | stack - 0x168 | x0 | x23 | x8
  unsigned long v77; // stack - 0x148 | x24 | x28
  long *v78; // d1 | stack - 0x130 | stack - 0x88 | x8
  unsigned long v79; // q1 | stack - 0x128 | stack - 0x80
  long v80; // stack - 0x120 | w8 | x0 | x24
  long v81; // stack - 0x118 | x1 | x28
  unsigned long v82; // stack - 0x100 | x0 | x27 | x8
  unsigned long v83; // stack - 0xf8 | x21 | x28
  undefined7 v84; // stack - 0xe8
  char v85; // stack - 0xe1
  undefined7 v86; // stack - 0xe0
  unsigned int v87; // stack - 0xd9
  unsigned int v88; // stack - 0xd5 | w8
  unsigned long v89; // stack - 0xc0
  unsigned long v90; // stack - 0xb8 | stack - 0xe0 | x8
  long *v91; // d0 | stack - 0x88 | stack - 0xb0
  unsigned long v92; // q0 | stack - 0x80 | stack - 0xa8
  char v93; // stack - 0x78 | stack - 0xa0 | w8 | w9
  undefined7 v94; // stack - 0x97
  long v95; // stack - 0x90 | x21 | x22 | x27
  long *v96; // d0 | d1 | stack - 0x88 | stack - 0xb0 | x9
  unsigned long v97; // q0 | q1 | stack - 0x80 | stack - 0xa8
  char v98; // stack - 0x78 | stack - 0xa0 | w8
  
  v23 = a4;
  v24 = a5;
  v25 = a6;
  v26 = a7;
  if (0 <= (long)a3) goto label_1021f76f4;
  v42 = 0;
  do {
    *(unsigned __int128 *)v8 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,a3);
    a2 = SUB168(*(unsigned __int128 *)v8,8);
    a1 = SUB168(*(unsigned __int128 *)v8,0);
    v23 = a4;
    v24 = a5;
    v25 = a6;
    v26 = a7;
    a0 = v27;
label_1021f76f4:
    if (!a3) goto label_1021f7750;
    a4 = v23;
    a5 = v24;
    a6 = v25;
    a7 = v26;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v42 = 1;
    v16 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1);
  } while (!v16);
  memcpy(v16,a2,a3);
  while( true ) {
    if (0 <= v24) { // branch-flip
      if (!v24) {
        v74 = (void *)0x1;
        goto label_1021f7790;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v42 = 1;
      v74 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v24,1);
      if (v74) goto label_1021f7774;
    }
    else {
      v42 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,v24);
label_1021f7750:
    v16 = (void *)0x1;
  }
label_1021f7774:
  memcpy(v74,v23,v24);
label_1021f7790:
  v54 = *(char *)&a1[0x1a];
  if (a1[0x16] != -1) { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,&a1[0x16]);
    v75 = *(unsigned long *)v9;
    v73 = (void *)*(unsigned long *)&v9[8];
    v72 = v78;
  }
  else {
    v75 = -1;
  }
  v55 = ((char *)a1)[0xd1];
  v56 = ((char *)a1)[0xd2];
  v42 = *a1;
  v1 = a1[1];
  v32 = a1[5];
  v22 = a1[6];
  v21 = v32 + v22 * 0x28;
  __RINvXs8_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorBz_E9from_iterINtNtNtBS_8adapters3map3MapINtNtB24_6filter6FilterINtNtNtBU_5slice4iter4IterNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageENCNvNtCs9gzNNEMJy83_12delta_runner12prompt_cache18system_prompt_text0ENCB4u_s_0EEB4y_(&v10,v32,v21);
  v47 = v77;
  if (v26) {
    v44 = v26 << 5;
    v28 = &((unsigned long *)v25)[3];
    v23 = v76;
    v45 = &((unsigned long *)v25)[3];
    do {
      v46 = &v45[4];
      v39 = *v45;
      v15 = v47 < v39;
      v47 -= v39;
      if ((v15) || (v17 = (void *)v28[-1], memcmp(v17,v23,v39))) goto label_1021f7860;
      v23 = &((char *)v23)[v39];
      v44 -= 0x20;
      v28 = v46;
      v45 = v46;
    } while (v44);
  }
  if (v47) { // branch-flip
label_1021f7860:
    if (v26) { // branch-flip
      if (9 <= v26) { // branch-flip
        v22 = 8;
        if (v26 & 7)
          v22 = v26 & 7;
        v21 = v26 - v22;
        v30 = &((long *)v25)[0x13];
        v44 = 0;
        v49 = 0;
        v50 = 0;
        v53 = 0;
        v63 = 0;
        v61 = 0;
        v59 = 0;
        v58 = 0;
        v57 = 0;
        v56 = 0;
        v55 = 0;
        v54 = 0;
        v65 = 0;
        v66 = 0;
        v67 = 0;
        v32 = v21;
        do {
          v44 = v30[-0x10] + v44;
          v49 = v30[-0xc] + v49;
          v50 = v30[-8] + v50;
          v53 = v30[-4] + v53;
          v68 = *v30 + CONCAT17(v63,CONCAT16(v61,CONCAT15(v59,CONCAT14(v58,CONCAT13(v57,CONCAT12(v56,CONCAT11(v55,v54)))))));
          v63 = (char)(v68 >> 0x38);
          v61 = (char)(v68 >> 0x30);
          v59 = (char)(v68 >> 0x28);
          v58 = (char)(v68 >> 0x20);
          v57 = (char)(v68 >> 0x18);
          v56 = (char)(v68 >> 0x10);
          v55 = (char)(v68 >> 8);
          v54 = (char)v68;
          v65 = v30[4] + v65;
          v66 = v30[8] + v66;
          v67 = v30[0xc] + v67;
          v30 = &v30[0x20];
          v32 -= 8;
        } while (v32);
        v32 = v66 + v68 + v50 + v44 + v67 + v65 + v53 + v49;
      }
      else {
        v21 = 0;
        v32 = 0;
      }
      v44 = v26 - v21;
      v30 = (long *)((long)v25 + v21 * 0x20 + 0x18);
      do {
        v29 = &v30[4];
        v32 = *v30 + v32;
        v44 -= 1;
        v30 = v29;
      } while (v44);
    }
    else {
      v32 = 0;
    }
    *(long *)a0[1] = v32;
    *(unsigned long *)&a0[1][8] = v77;
    *a0 = dat_107397510;
  }
  else {
    v44 = a1[8];
    v47 = a1[9];
    v18 = (struct_12 *)(*dat_1099fcff8)();
    if (v18->field_0x10 != '\x01') { // branch-flip
      *(unsigned __int128 *)v8 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v81 = SUB168(*(unsigned __int128 *)v8,8);
      v80 = SUB168(*(unsigned __int128 *)v8,0);
      v18->field_0x8 = v81;
      v18->field_0x10 = 1;
    }
    else {
      v80 = v18->field_0x0;
      v81 = v18->field_0x8;
    }
    v18->field_0x0 = v80 + 1;
    __RINvMsa_NtCs3fRkGY2FHAU_9hashbrown3rawNtB6_13RawTableInner22fallible_with_capacityNtNtCshxvaOLs88l5_5alloc5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&v11,0x10,8,v47,1);
    memcpy(&v9[1],&v94,7);
    v9[0] = v11;
    *(unsigned long *)&v9[8] = v95;
    v78 = v96;
    v79 = v97;
    v49 = v47 * 0x38;
    if (v47 <= 0x249249249249249) goto label_1021f7a48;
    v43 = 0;
    do {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v43,v49);
label_1021f7a48:
      if (!v49) {
        v39 = 0;
        v19 = 8;
        goto label_1021f7a78;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v43 = 8;
      v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v49,8);
    } while (!v19);
    v39 = v47;
label_1021f7a78:
    v83 = 0;
    v13 = v39; // branch-flip
    v82 = v19;
    if (v47) {
      v49 = v47 << 7;
      do {
        v43 = *(unsigned long *)(v44 + 8);
        v2 = *(unsigned long *)(v44 + 0x10);
        if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapReuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCs9gzNNEMJy83_12delta_runner(v9,v43,v2) & 1) {
          v42 = 1;
label_1021f7b9c:
          if (v83) {
            v20 = (unsigned long *)(v82 + 8);
            v26 = v83;
            do {
              if (v20[-1])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v20,v20[-1],1);
              v20 = &v20[7];
              v26 -= 1;
            } while (v26);
          }
          if (v13)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v13 * 0x38,8);
          if ((*(unsigned long *)&v9[8]) && (v32 = *(unsigned long *)&v9[8] * 0x11 + 0x19, v32))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9 + *(unsigned long *)&v9[8] * -0x10 + -0x10,v32,8);
          *(unsigned long *)&(*a0)[8] = v42;
          *(long *)a0[1] = v49;
          *(unsigned long *)*a0 = 2;
          goto label_1021f7948;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v12,v44);
        __RINvNtCsdNV5Aq88hmr_5agent16input_accounting17hash_serializableNtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestToolECs9gzNNEMJy83_12delta_runner(&v11,v44);
        if (v11 == '\x01') {
          if (v12)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v12,1);
          v42 = 2;
          v49 = v95;
          goto label_1021f7b9c;
        }
        v50 = v95;
        v47 = v83;
        v88 = *(unsigned int *)((long)(unsigned int *)((unsigned long)&v11 | 1) + 3);
        v91 = v96;
        v92 = v97;
        v93 = v98;
        v85 = (char)((unsigned long)v89 >> 0x38);
        v84 = (undefined7)v89;
        v14 = v12;
        *(char *)&v87 = (char)((unsigned long)v90 >> 0x38);
        v87 = CONCAT31((undefined3)*(unsigned int *)((unsigned long)&v11 | 1),(char)v87);
        v86 = (undefined7)v90;
        if (v83 == v13)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCsdUSM20XaA0S_8indexmap6BucketNtNtB7_6string6StringNtCsiugNVz9J4Up_9redaction9PlaintextEE8grow_oneCs9gzNNEMJy83_12delta_runner(&v13);
        v44 += 0x80;
        v30 = (long *)(v82 + v47 * 0x38);
        *v30 = v14;
        v30[1] = CONCAT17(v85,v84);
        *(unsigned long *)((long)v30 + 0xf) = CONCAT71(v86,v85);
        *(unsigned long *)((long)v30 + 0x17) = CONCAT44(v88,v87);
        *(long *)((long)v30 + 0x1f) = v50;
        *(unsigned long *)&v8[8] = v92;
        *(unsigned long *)v8 = (unsigned long)v91;
        *(char (*)[16])((long)v30 + 0x27) = *(unsigned __int128 *)v8;
        ((char *)v30)[0x37] = v93;
        v47 += 1;
        v49 -= 0x80;
        v83 = v47;
      } while (v49);
      v39 = v13;
      v19 = v82;
    }
    else {
      v47 = 0;
    }
    if ((*(unsigned long *)&v9[8]) && (v44 = *(unsigned long *)&v9[8] * 0x11 + 0x19, v44))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9 + *(unsigned long *)&v9[8] * -0x10 + -0x10,v44,8);
    v44 = v26 * 0x21;
    v36 = v26;
    if (0 <= v44) goto label_1021f7c7c;
    v43 = 0;
    v33 = v19;
    do {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v43,v44);
      v36 = v31;
      v19 = v33;
label_1021f7c7c:
      if (!v36) {
        v20 = (unsigned long *)0x1;
        goto label_1021f7cfc;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v43 = 1;
      v20 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v44,1);
      v33 = v39;
    } while (!v20);
    v40 = &((unsigned long *)v25)[3];
    v41 = v20;
    v36 = v26;
    do {
      v57 = *(char *)&v40[-3];
      __RNvNtCsdNV5Aq88hmr_5agent16input_accounting10hash_bytes(&v9[1],v40[-1],*v40);
      memcpy(&v8,&v9,0x10);
      v9[0] = v57;
      memcpy(&v48,&v9,0x10);
      *(char *)&v41[4] = (char)v80;
      *(unsigned long *)&v9[8] = SUB168(*(unsigned __int128 *)v8,8);
      *(unsigned long *)&v7[8] = v79;
      *(unsigned long *)v7 = (unsigned long)v78;
      *v41 = *(unsigned long *)v9;
      v41[1] = *(unsigned long *)&v9[8];
      *(char (*)[16])&v41[2] = *(unsigned __int128 *)v7;
      v41 = (unsigned long *)((long)v41 + 0x21);
      v40 = &v40[4];
      v36 -= 1;
      memcpy(&v9,&v48,0x10);
    } while (v36);
label_1021f7cfc:
    v14 = 0;
    *(unsigned long *)&v9[8] = v21;
    *(unsigned long *)v9 = v32;
    v78 = &v14;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecAhj20_EINtB2_12SpecFromIterBU_INtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB1r_3map3MapINtNtB1r_6filter6FilterINtNtNtB1v_5slice4iter4IterNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageENCNvMs1_NtCs9gzNNEMJy83_12delta_runner12prompt_cacheNtB4I_22PromptCacheFingerprint3news0_0ENvNtCsdNV5Aq88hmr_5agent16input_accounting19message_fingerprintEINtNtB1v_6result6ResultNtNtB1v_7convert10InfallibleNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEEE9from_iterB4K_(&v11,v9);
    v44 = v14;
    if (v14) { // branch-flip
      if (CONCAT71(v94,v11))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,CONCAT71(v94,v11) << 5,1);
    }
    else {
      v44 = v95;
      if (CONCAT71(v94,v11) != -1) {
        if (v22) { // branch-flip
          if (0x10 <= v22) { // branch-flip
            if (0x40 <= v22) { // branch-flip
              v33 = v22 & 0xffffffffffffffc0;
              v49 = 0;
              v50 = 0;
              v51[8] = 1;
              *(unsigned long *)v51 = 0x101010101010101;
              v51[9] = 1;
              v51[10] = 1;
              v51[0xb] = 1;
              v51[0xc] = 1;
              v51[0xd] = 1;
              v51[0xe] = 1;
              v51[0xf] = 1;
              v36 = v22 & 0xffffffffffffffc0;
              v64 = 0;
              v62 = 0;
              v60 = 0;
              v63 = 0;
              v61 = 0;
              v59 = 0;
              v58 = 0;
              v57 = 0;
              v53 = 0;
              v65 = 0;
              v66 = 0;
              v67 = 0;
              v68 = 0;
              v44 = v32;
              do {
                Hint_Prefetch(v44 + 0xa20,0,0,0);
                Hint_Prefetch(v44 + 0xa70,0,0,0);
                v69[0] = *(char *)(v44 + 0x20);
                v69[1] = *(char *)(v44 + 0x48);
                Hint_Prefetch(v44 + 0xac0,0,0,0);
                v69[2] = *(char *)(v44 + 0x70);
                v69[3] = *(char *)(v44 + 0x98);
                Hint_Prefetch(v44 + 0xb10,0,0,0);
                v69[4] = *(char *)(v44 + 0xc0);
                v69[5] = *(char *)(v44 + 0xe8);
                Hint_Prefetch(v44 + 0xb60,0,0,0);
                v69[6] = *(char *)(v44 + 0x110);
                v69[7] = *(char *)(v44 + 0x138);
                Hint_Prefetch(v44 + 0xbb0,0,0,0);
                v69[8] = *(char *)(v44 + 0x160);
                v69[9] = *(char *)(v44 + 0x188);
                Hint_Prefetch(v44 + 0xc00,0,0,0);
                v69[10] = *(char *)(v44 + 0x1b0);
                v69[0xb] = *(char *)(v44 + 0x1d8);
                Hint_Prefetch(v44 + 0xc50,0,0,0);
                v69[0xc] = *(char *)(v44 + 0x200);
                v69[0xd] = *(char *)(v44 + 0x228);
                v69[0xe] = *(char *)(v44 + 0x250);
                v69[0xf] = *(char *)(v44 + 0x278);
                Hint_Prefetch(v44 + 0xca0,0,0,0);
                Hint_Prefetch(v44 + 0xcf0,0,0,0);
                v70[0] = *(char *)(v44 + 0x2a0);
                v70[1] = *(char *)(v44 + 0x2c8);
                Hint_Prefetch(v44 + 0xd40,0,0,0);
                v70[2] = *(char *)(v44 + 0x2f0);
                v70[3] = *(char *)(v44 + 0x318);
                Hint_Prefetch(v44 + 0xd90,0,0,0);
                v70[4] = *(char *)(v44 + 0x340);
                v70[5] = *(char *)(v44 + 0x368);
                Hint_Prefetch(v44 + 0xde0,0,0,0);
                v70[6] = *(char *)(v44 + 0x390);
                v70[7] = *(char *)(v44 + 0x3b8);
                Hint_Prefetch(v44 + 0xe30,0,0,0);
                v70[8] = *(char *)(v44 + 0x3e0);
                v70[9] = *(char *)(v44 + 0x408);
                Hint_Prefetch(v44 + 0xe80,0,0,0);
                v70[10] = *(char *)(v44 + 0x430);
                v70[0xb] = *(char *)(v44 + 0x458);
                Hint_Prefetch(v44 + 0xed0,0,0,0);
                v70[0xc] = *(char *)(v44 + 0x480);
                v70[0xd] = *(char *)(v44 + 0x4a8);
                v70[0xe] = *(char *)(v44 + 0x4d0);
                v70[0xf] = *(char *)(v44 + 0x4f8);
                Hint_Prefetch(v44 + 0xf20,0,0,0);
                Hint_Prefetch(v44 + 0xf70,0,0,0);
                v71[0] = *(char *)(v44 + 0x520);
                v71[1] = *(char *)(v44 + 0x548);
                Hint_Prefetch(v44 + 0xfc0,0,0,0);
                v71[2] = *(char *)(v44 + 0x570);
                v71[3] = *(char *)(v44 + 0x598);
                Hint_Prefetch(v44 + 0x1010,0,0,0);
                v71[4] = *(char *)(v44 + 0x5c0);
                v71[5] = *(char *)(v44 + 0x5e8);
                Hint_Prefetch(v44 + 0x1060,0,0,0);
                v71[6] = *(char *)(v44 + 0x610);
                v71[7] = *(char *)(v44 + 0x638);
                Hint_Prefetch(v44 + 0x10b0,0,0,0);
                v71[8] = *(char *)(v44 + 0x660);
                v71[9] = *(char *)(v44 + 0x688);
                Hint_Prefetch(v44 + 0x1100,0,0,0);
                v71[10] = *(char *)(v44 + 0x6b0);
                v71[0xb] = *(char *)(v44 + 0x6d8);
                Hint_Prefetch(v44 + 0x1150,0,0,0);
                v71[0xc] = *(char *)(v44 + 0x700);
                v71[0xd] = *(char *)(v44 + 0x728);
                v71[0xe] = *(char *)(v44 + 0x750);
                v71[0xf] = *(char *)(v44 + 0x778);
                Hint_Prefetch(v44 + 0x11a0,0,0,0);
                Hint_Prefetch(v44 + 0x11f0,0,0,0);
                Hint_Prefetch(v44 + 0x1240,0,0,0);
                Hint_Prefetch(v44 + 0x1290,0,0,0);
                Hint_Prefetch(v44 + 0x12e0,0,0,0);
                Hint_Prefetch(v44 + 0x1330,0,0,0);
                Hint_Prefetch(v44 + 0x1380,0,0,0);
                Hint_Prefetch(v44 + 0x13d0,0,0,0);
                *(unsigned __int128 *)v8 = NEON_udot(*(unsigned __int128 *)v69,*(unsigned __int128 *)v51,1);
                v49 = v49 + (unsigned long)SUB164(*(unsigned __int128 *)v8,0) + (SUB168(*(unsigned __int128 *)v8,8) & 0xffffffff);
                v50 = v50 + (unsigned long)SUB164(*(unsigned __int128 *)v8,4) + (SUB168(*(unsigned __int128 *)v8,8) >> 0x20);
                *(unsigned __int128 *)v8 = NEON_udot(*(unsigned __int128 *)v70,*(unsigned __int128 *)v51,1);
                v5 = CONCAT17(v64,CONCAT16(v62,CONCAT15(v60,CONCAT14(v63,CONCAT13(v61,CONCAT12(v59,CONCAT11(v58,v57))))))) + (unsigned long)SUB164(*(unsigned __int128 *)v8,0) + (SUB168(*(unsigned __int128 *)v8,8) & 0xffffffff);
                v64 = (char)(v5 >> 0x38);
                v62 = (char)(v5 >> 0x30);
                v60 = (char)(v5 >> 0x28);
                v63 = (char)(v5 >> 0x20);
                v61 = (char)(v5 >> 0x18);
                v59 = (char)(v5 >> 0x10);
                v58 = (char)(v5 >> 8);
                v57 = (char)v5;
                v53 = v53 + (unsigned long)SUB164(*(unsigned __int128 *)v8,4) + (SUB168(*(unsigned __int128 *)v8,8) >> 0x20);
                *(unsigned __int128 *)v8 = NEON_udot(*(unsigned __int128 *)v71,*(unsigned __int128 *)v51,1);
                v65 = v65 + (unsigned long)SUB164(*(unsigned __int128 *)v8,0) + (SUB168(*(unsigned __int128 *)v8,8) & 0xffffffff);
                v66 = v66 + (unsigned long)SUB164(*(unsigned __int128 *)v8,4) + (SUB168(*(unsigned __int128 *)v8,8) >> 0x20);
                v6[1] = *(char *)(v44 + 0x7c8);
                v6[0] = *(char *)(v44 + 0x7a0);
                v6[2] = *(char *)(v44 + 0x7f0);
                v6[3] = *(char *)(v44 + 0x818);
                v6[4] = *(char *)(v44 + 0x840);
                v6[5] = *(char *)(v44 + 0x868);
                v6[6] = *(char *)(v44 + 0x890);
                v6[7] = *(char *)(v44 + 0x8b8);
                v6[8] = *(char *)(v44 + 0x8e0);
                v6[9] = *(char *)(v44 + 0x908);
                v6[10] = *(char *)(v44 + 0x930);
                v6[0xb] = *(char *)(v44 + 0x958);
                v6[0xc] = *(char *)(v44 + 0x980);
                v6[0xd] = *(char *)(v44 + 0x9a8);
                v6[0xe] = *(char *)(v44 + 0x9d0);
                v6[0xf] = *(char *)(v44 + 0x9f8);
                *(unsigned __int128 *)v8 = NEON_udot(*(unsigned __int128 *)v6,*(unsigned __int128 *)v51,1);
                v67 = v67 + (unsigned long)SUB164(*(unsigned __int128 *)v8,0) + (SUB168(*(unsigned __int128 *)v8,8) & 0xffffffff);
                v68 = v68 + (unsigned long)SUB164(*(unsigned __int128 *)v8,4) + (unsigned long)SUB164(*(unsigned __int128 *)v8,0xc);
                v44 += 0xa00;
                v36 -= 0x40;
              } while (v36);
              v44 = v67 + v65 + v5 + v49 + v68 + v66 + v53 + v50;
              if (v22 != v33) {
                v36 = v33;
                if (!(v22 & 0x30)) goto label_1021f81d4;
                goto label_1021f810c;
              }
            }
            else {
              v44 = 0;
              v36 = 0;
label_1021f810c:
              v33 = v22 & 0xfffffffffffffff0;
              v53 = 0;
              v50 = v36 - v33;
              v49 = v32 + v36 * 0x28;
              v52[8] = 1;
              *(unsigned long *)v52 = 0x101010101010101;
              v52[9] = 1;
              v52[10] = 1;
              v52[0xb] = 1;
              v52[0xc] = 1;
              v52[0xd] = 1;
              v52[0xe] = 1;
              v52[0xf] = 1;
              do {
                v4[9] = *(char *)(v49 + 0x188);
                v4[8] = *(char *)(v49 + 0x160);
                v4[10] = *(char *)(v49 + 0x1b0);
                v4[0xb] = *(char *)(v49 + 0x1d8);
                v4[0xc] = *(char *)(v49 + 0x200);
                v4[0xd] = *(char *)(v49 + 0x228);
                v4[0xe] = *(char *)(v49 + 0x250);
                v4[0xf] = *(char *)(v49 + 0x278);
                v4[1] = *(char *)(v49 + 0x48);
                v4[0] = *(char *)(v49 + 0x20);
                v4[2] = *(char *)(v49 + 0x70);
                v4[3] = *(char *)(v49 + 0x98);
                v4[4] = *(char *)(v49 + 0xc0);
                v4[5] = *(char *)(v49 + 0xe8);
                v4[6] = *(char *)(v49 + 0x110);
                v4[7] = *(char *)(v49 + 0x138);
                *(unsigned __int128 *)v8 = NEON_udot(*(unsigned __int128 *)v4,*(unsigned __int128 *)v52,1);
                v44 = v44 + (unsigned long)SUB164(*(unsigned __int128 *)v8,0) + (SUB168(*(unsigned __int128 *)v8,8) & 0xffffffff);
                v53 = v53 + (unsigned long)SUB164(*(unsigned __int128 *)v8,4) + (SUB168(*(unsigned __int128 *)v8,8) >> 0x20);
                v49 += 0x280;
                v50 += 0x10;
              } while (v50);
              v44 += v53;
              if (v22 != v33) goto label_1021f81d4;
            }
          }
          else {
            v33 = 0;
            v44 = 0;
label_1021f81d4:
            v49 = v22 - v33;
            v35 = (unsigned char *)(v32 + v33 * 0x28 + 0x20);
            do {
              v34 = &v35[0x28];
              v44 += (unsigned long)*v35;
              v49 -= 1;
              v35 = v34;
            } while (v49);
          }
          do {
            if (*(long *)(v32 + 0x10)) {
              v28 = *(unsigned long **)(v32 + 8);
              do {
                v45 = &v28[0x14];
                v22 = *v28 ^ 0x8000000000000000;
                if (0 <= (long)*v28)
                  v22 = 4;
                if (!(1L << (v22 & 0x3f) & 0x57U)) {
                  if (v22 != 5) {
label_1021f8278:
                    v57 = 1;
                    goto label_1021f8280;
                  }
                  v49 = v28[3] * 0x18;
                  v37 = (char *)v28[2];
                  while (v49) {
                    v38 = &v37[0x18];
                    v3 = *v37;
                    v49 -= 0x18;
                    v37 = v38;
                    if (v3 != '\xff') goto label_1021f8278;
                  }
                }
                v28 = v45;
              } while (v45 != &(*(unsigned long **)(v32 + 8))[*(long *)(v32 + 0x10) * 0x14]);
            }
            v32 += 0x28;
          } while (v32 != v21);
          v57 = 0;
        }
        else {
          v44 = 0;
          v57 = 0;
        }
label_1021f8280:
        *(unsigned long *)*a0 = v42;
        *(unsigned long *)&(*a0)[8] = v1;
        *(unsigned long *)a0[1] = a3;
        *(void **)&a0[1][8] = v16;
        *(unsigned long *)a0[2] = a3;
        *(unsigned long *)&a0[2][8] = v24;
        *(void **)a0[3] = v74;
        *(unsigned long *)&a0[3][8] = v24;
        *(long *)a0[4] = v75;
        *(void **)&a0[4][8] = v73;
        *(long **)a0[5] = v72;
        a0[5][8] = v54;
        a0[5][9] = v55;
        a0[5][10] = v56;
        *(unsigned long *)a0[6] = v39;
        *(unsigned long *)&a0[6][8] = v19;
        *(unsigned long *)a0[7] = v47;
        *(unsigned long *)&a0[7][8] = v26;
        *(unsigned long **)a0[8] = v20;
        *(unsigned long *)&a0[8][8] = v26;
        *(long *)a0[9] = CONCAT71(v94,v11);
        *(long *)&a0[9][8] = v95;
        *(long **)a0[10] = v96;
        *(long *)&a0[10][8] = v44;
        a0[0xb][0] = v57;
        if (!v10)
          return;
        v73 = v76;
        v75 = v10;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v75,1); // return-dupe
        return;
      }
    }
    *(long *)a0[1] = v44;
    *(unsigned long *)&v48[8] = 2;
    *(unsigned long *)v48 = 2;
    *a0 = *(unsigned __int128 *)v48;
    if (v26)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v26 * 0x21,1);
    if (v47) {
      v20 = (unsigned long *)(v19 + 8);
      do {
        if (v20[-1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v20,v20[-1],1);
        v20 = &v20[7];
        v47 -= 1;
      } while (v47);
    }
    if (v39)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v39 * 0x38,8);
  }
label_1021f7948:
  if (v10)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,v10,1);
  if (a3)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,a3,1);
  if (v24)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v24,1);
  if (0xfffffffffffffffd < (unsigned long)(v75 - 1U))
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v75,1);
  return;
}
