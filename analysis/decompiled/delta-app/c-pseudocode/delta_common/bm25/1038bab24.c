// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::bm25::GroupedBm25Search>::new
// Address: 0x1038bab24; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCs5yj3heXl1W2_12delta_common4bm25NtB5_17GroupedBm25Search3new(char (*a0)[16],unsigned char *a1,long a2,char (*a3)[16]) // return-dupe x2
{
  long v1; // x0 | x20
  unsigned int v2; // w10
  int v3; // tmp
  unsigned char v4; // tmp
  char v5 [16]; // q0 | stack - 0x1b0 | stack - 0x1b8 | x1:x0
  char v6 [16]; // q0 | stack - 0x100 | stack - 0x108
  char v7 [16]; // stack - 0xd8
  undefined8 v8; // stack - 0xb8 | stack - 0xc0 | x19 | x20 | x22
  undefined8 v9; // stack - 0xb8 | stack - 0xe8 | x19 | x22 | x23
  undefined8 v10; // stack - 0xa8 | stack - 0xe8 | x20
  undefined8 v11; // stack - 0x1c0 | stack - 0xb0 | stack - 0xe0 | x23
  char v12 [16]; // q0 | q1 | ram 0x1097097f0 | stack - 0x208 | stack - 0xc0 | x1 | x19 | x20 | x21 | x22 | x23 | x25 | x9
  char v13 [24]; // stack - 0x168
  long *v14; // d0 | ram 0x1097097e8 | stack - 0x1a0 | stack - 0x210 | x21 | x22 | x9
  unsigned long v15; // stack - 0x1b8 | x8
  long v16; // stack - 0x150 | x8
  unsigned long v17; // stack - 0x108 | stack - 0xe0 | x11
  char v18 [16]; // d0 | d1 | q0 | q1 | ram 0x1097097e8 | ram 0x1097097f0 | stack - 0x208 | stack - 0x210 | stack - 0xb0 | stack - 0xe8 | stack - 0xf0 | x0 | x20 | x22 | x23 | x24 | x25 | x26 | x27 | x8 | x9
  long v19; // stack - 0x138 | x8
  long v20; // d0 | stack - 0x120 | x8
  char v21 [16]; // q0 | q1 | ram 0x1097097f8 | stack - 0x108 | stack - 0x1c0 | stack - 0x220 | stack - 0xd8 | stack - 0xe0 | x11 | x21 | x23 | x8
  struct_162 *v22; // stack - 0x1f8 | x0 | x19 | x25
  char (*v23)[16]; // x0 | x20
  void *v24; // x0
  void *v25; // x1
  unsigned long v26; // x2 | x9
  unsigned long v27; // x2 | x22 | x25 | x8 | x9
  unsigned long *v28; // x19 | x23 | x8
  unsigned long v29; // x22 | x25 | x8
  long *v30; // stack - 0x130 | stack - 0x1e0 | stack - 0x230 | x0 | x21 | x22 | x23 | x24 | x25 | x27 | x8 | x9
  long v31; // d0 | stack - 0x128 | stack - 0x1c8 | stack - 0xa8 | stack - 0xd8 | x1 | x11 | x19 | x20 | x21 | x8 | x9
  unsigned long v32; // d0 | x10 | x23
  unsigned long v33; // d0 | x11 | x12 | x19
  long *v34; // stack - 0x130 | stack - 0x1e0 | stack - 0xf0 | x19 | x21 | x22 | x24 | x25 | x26 | x27 | x8
  long v35; // x19
  bool v36; // w10 | w20
  bool v37; // w20
  unsigned int v38; // w10 | w20
  long v39; // x21 | x24
  unsigned long v40; // stack - 0x1a8 | stack - 0x1d8 | x0 | x19 | x22 | x23 | x25
  long *v41; // x22 | x25 | x27
  long v42; // x22 | x23 | x8
  long v43; // d0 | stack - 0x1c0 | stack - 0xb0 | stack - 0xe8 | stack - 0xf0 | x0 | x22 | x8 | x9
  unsigned char *v44; // stack - 0x248 | stack - 0x260 | x21 | x23
  unsigned char *v45; // stack - 0x248 | stack - 0x260 | x19 | x21 | x23
  long v46; // x22 | x23 | x8
  unsigned char *v47; // stack - 0x228 | stack - 0x238 | x0 | x24 | x8 | x9
  long *v48; // d0 | ram 0x1097097e8 | stack - 0x1a0 | stack - 0x210 | stack - 0xf0 | x21 | x22 | x24 | x25
  long *v49; // x25
  unsigned long *v50; // x26 | x28
  unsigned long *v51; // x20 | x26
  unsigned long *v52; // x27
  long v53; // stack - 0x110 | x24 | x27
  unsigned long v54; // stack - 0x1a8 | stack - 0xa0 | x23 | x25 | x26 | x27 | x28
  long v55; // d0 | stack - 0x148 | stack - 0x240 | stack - 0xf0 | x0 | x1 | x11 | x25 | x8 | x9
  char v56 [16]; // d0 | q0
  long v57; // d0 | stack - 0x110 | stack - 0xa8 | x1 | x20 | x21 | x22 | x23 | x24 | x27 | x8
  long v58; // d0 | stack - 0x118 | stack - 0x1d0 | x8
  long v59; // d0 | q0 | ram 0x1097097f0 | stack - 0x198 | stack - 0x208 | stack - 0xd8 | x1 | x19 | x21
  long v60; // d0 | stack - 0x140 | stack - 0x188 | stack - 0x268 | x1 | x19 | x20 | x21 | x24
  char v61 [16]; // q0 | q1 | ram 0x1097097f8 | stack - 0x220 | x1:x0
  long v62; // stack - 0x138 | stack - 0x270 | x8
  unsigned char *v63; // stack - 0x248 | x23
  long *v64; // stack - 0x130 | stack - 0x230 | x0 | x24 | x8 | x9
  unsigned char *v65; // stack - 0x228 | stack - 0x238 | x0 | x24 | x8 | x9
  long *v66; // stack - 0x1f0 | x10 | x8
  long v67; // stack - 0x1b0 | x8
  unsigned long v68; // stack - 0x1a8 | x25 | x28 | x8
  long v69; // q0 | ram 0x1097097f0 | stack - 0x198 | stack - 0x208 | x19
  char v70 [16]; // q0 | q1 | ram 0x1097097f8 | stack - 0x190 | stack - 0x220 | x20
  unsigned long v71; // stack - 0x180 | x0
  unsigned long v72; // stack - 0x178 | x1
  long v73; // stack - 0x148 | stack - 0x240 | x0 | x8 | x9
  long v74; // stack - 0x140 | stack - 0x268 | x19 | x21
  long *v75; // stack - 0x130 | stack - 0x230 | x0 | x24 | x8 | x9
  long v76; // stack - 0x128 | x19 | x8
  long v77; // q0 | stack - 0x118 | stack - 0x1d0 | x8
  long v78; // stack - 0x110 | x24 | x27 | x9
  long v79; // stack - 0x100 | stack - 0xe8 | stack - 0xf0 | x10
  long v80; // stack - 0xf8 | x8 | x9
  unsigned long v81; // stack - 0xd0 | x0
  unsigned long v82; // stack - 0xc8 | x1
  char v83 [16]; // q0 | q1 | ram 0x1097097f8 | stack - 0x220 | stack - 0xb0 | stack - 0xe8 | x0 | x2 | x20 | x23 | x8
  unsigned long v84; // stack - 0xa0 | x0 | x26
  unsigned long v85; // stack - 0x98 | x1
  unsigned long v86; // stack - 0x90
  unsigned long v87; // stack - 0x88
  unsigned short v88; // stack - 0x80
  
  v15 = 0;
  v67 = 8;
  v68 = 0;
  v22 = (struct_162 *)(*dat_1099fcff8)();
  if (v22->field_0x10 != '\x01') goto label_1038bb9c8;
  v71 = v22->field_0x0;
  v72 = v22->field_0x8;
  while( true ) {
    v22->field_0x0 = v71 + 1;
    v61 = dat_1097097f8;
    v59 = dat_1097097f0;
    v48 = dat_1097097e8;
    v14 = dat_1097097e8;
    v69 = dat_1097097f0;
    memcpy(&v70,&dat_1097097f8,0x10);
    v63 = NULL;
    v45 = NULL;
    v65 = a1;
    v36 = 0;
label_1038babcc:
    do {
      v44 = v45;
      if (v36) {
        v60 = ((long *)*a3)[1];
        v55 = *(long *)a3[1];
        v31 = v55 * 0x30;
        if (v55) {
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v31,8);
          if (v43) goto label_1038bb608;
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v31);
        }
        v43 = 8;
label_1038bb608:
        *(unsigned long *)&v7[8] = 0;
        *(unsigned long *)v7 = *(unsigned long *)&v21[8];
        *(unsigned __int128 *)v21 = *(unsigned __int128 *)v7 << 0x40;
        *(unsigned long *)v83 = v43;
        *(unsigned long *)&v12[8] = 0;
        *(unsigned long *)v12 = (unsigned long)v21;
        *(long *)v18 = (long *)v55;
        *(long *)&v18[8] = v43;
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterNtNtCs5yj3heXl1W2_12delta_common4bm2514SearchDocumentENCNvMs0_B1p_NtB1p_17GroupedBm25Search3news2_0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB2Z_8for_each4callB1n_NCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB4f_3VecB1n_E14extend_trustedBN_E0E0EB1r_(v60,v60 + v31,v12);
        v9 = *(unsigned long *)&v18[8];
        v8 = (unsigned long)*(unsigned long *)v18;
        v11 = *(unsigned long *)v21;
        *(unsigned long *)&v5[8] = v67;
        *(unsigned long *)v5 = v15;
        *a0 = *(unsigned __int128 *)v5;
        *(unsigned long *)a0[1] = v68;
        if (v22->field_0x10 != '\x01') { // branch-flip
          *(unsigned __int128 *)v5 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v82 = SUB168(*(unsigned __int128 *)v5,8);
          v81 = SUB168(*(unsigned __int128 *)v5,0);
          v22->field_0x8 = v82;
          v22->field_0x10 = 1;
        }
        else {
          v81 = v22->field_0x0;
          v82 = v22->field_0x8;
        }
        v22->field_0x0 = v81 + 1;
        *(long **)v18 = v48;
        *(long *)&v18[8] = v59;
        memcpy(&v21,&v61,0x10);
        *(unsigned __int128 *)v83 = ZEXT816(1) << 0x40;
        v84 = 0;
        v85 = 1;
        v86 = 1;
        v87 = 0;
        v88 = 1;
        *(unsigned long *)&v12[8] = 0;
        *(unsigned long *)v12 = (unsigned long)v18;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1W_3map3MapIB1S_INtNtNtB20_3str4iter5SplitNCNvNtCs5yj3heXl1W2_12delta_common4bm255words0ENCB3z_s_0ENvMs3_NtB6_3stre12to_lowercaseENCNvB3B_13unique_tokens0EE9from_iterB3D_(&v17,v12);
        v10 = *(unsigned long *)&v18[8];
        if (*(unsigned long *)&v18[8]) {
          if (*(unsigned long *)&v21[8]) {
            v30 = (long *)&((undefined8)*(unsigned long *)v18)[1];
            v31 = **(unsigned long *)v18;
            v40 = CONCAT17(-(0 <= v31),CONCAT16(-('\0' <= (char)((unsigned long)v31 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v31 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v31 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v31 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v31 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v31 >> 8)),-('\0' <= (char)v31)))))))) & 0x8080808080808080;
            v34 = *(unsigned long *)v18;
            v31 = *(unsigned long *)&v21[8];
            do {
              while (!v40) {
                v41 = &v30[1];
                v43 = *v30;
                v34 = &v34[-0x18];
                v40 = CONCAT17(-(0 <= v43),CONCAT16(-('\0' <= (char)((unsigned long)v43 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v43 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v43 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v43 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v43 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v43 >> 8)),-('\0' <= (char)v43)))))))) & 0x8080808080808080;
                v30 = v41;
              }
              v54 = (v40 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v40 >> 7 & 0xff00ff00ff00ff) << 8;
              v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
              v3 = (unsigned long)LZCOUNT(v54 >> 0x20 | v54 << 0x20) >> 3;
              if (v34[-v3 * 3L + -3])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34[-v3 * 3L + -2],v34[-v3 * 3L + -3],1);
              v40 = v40 - 1 & v40;
              v31 -= 1;
            } while (v31);
          }
          v31 = v10 * 0x19 + 0x21;
          if (v31)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((long *)&((undefined8)*(unsigned long *)v18)[v10 * -3 + -3],v31,8);
        }
        *(unsigned long *)&v21[8] = v79 + v80 * 0x18;
        *(unsigned long *)v21 = v17;
        __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringfEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB15_fEE9from_iterINtNtNtB1Q_8adapters3map3MapINtNtNtB19_3vec9into_iter8IntoIterB15_ENCNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4d_10Bm25Search3new0EEB4f_(v12,v18);
        __RNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4_10Bm25Search16from_query_terms(&a0[4][8],v12,v60,v55);
        if (v22->field_0x10 != '\x01') { // branch-flip
          *(unsigned __int128 *)v5 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v82 = SUB168(*(unsigned __int128 *)v5,8);
          v81 = SUB168(*(unsigned __int128 *)v5,0);
          v22->field_0x8 = v82;
          v22->field_0x10 = 1;
        }
        else {
          v81 = v22->field_0x0;
          v82 = v22->field_0x8;
        }
        v22->field_0x0 = v81 + 1;
        *(long **)v18 = v48;
        *(long *)&v18[8] = v59;
        memcpy(&v21,&v61,0x10);
        *(unsigned __int128 *)v83 = ZEXT816(1) << 0x40;
        v84 = 0;
        v85 = 1;
        v86 = 1;
        v87 = 0;
        v88 = 1;
        *(unsigned long *)&v12[8] = 0;
        *(unsigned long *)v12 = (unsigned long)v18;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1W_3map3MapIB1S_INtNtNtB20_3str4iter5SplitNCNvNtCs5yj3heXl1W2_12delta_common4bm255words0ENCB3z_s_0ENvMs3_NtB6_3stre12to_lowercaseENCNvB3B_13unique_tokens0EE9from_iterB3D_(&v17,v12);
        v10 = *(unsigned long *)&v18[8];
        if (*(unsigned long *)&v18[8]) {
          if (*(unsigned long *)&v21[8]) {
            v34 = (long *)&((undefined8)*(unsigned long *)v18)[1];
            v59 = **(unsigned long *)v18;
            v40 = CONCAT17(-(0 <= v59),CONCAT16(-('\0' <= (char)((unsigned long)v59 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v59 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v59 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v59 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v59 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v59 >> 8)),-('\0' <= (char)v59)))))))) & 0x8080808080808080;
            v48 = *(unsigned long *)v18;
            v59 = *(unsigned long *)&v21[8];
            do {
              while (!v40) {
                v30 = &v34[1];
                v60 = *v34;
                v48 = &v48[-0x18];
                v40 = CONCAT17(-(0 <= v60),CONCAT16(-('\0' <= (char)((unsigned long)v60 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v60 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v60 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v60 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v60 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v60 >> 8)),-('\0' <= (char)v60)))))))) & 0x8080808080808080;
                v34 = v30;
              }
              v54 = (v40 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v40 >> 7 & 0xff00ff00ff00ff) << 8;
              v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
              v3 = (unsigned long)LZCOUNT(v54 >> 0x20 | v54 << 0x20) >> 3;
              if (v48[-v3 * 3L + -3])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48[-v3 * 3L + -2],v48[-v3 * 3L + -3],1);
              v40 = v40 - 1 & v40;
              v59 -= 1;
            } while (v59);
          }
          v59 = v10 * 0x19 + 0x21;
          if (v59)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((long *)&((undefined8)*(unsigned long *)v18)[v10 * -3 + -3],v59,8);
        }
        *(unsigned long *)&v21[8] = v79 + v80 * 0x18;
        *(unsigned long *)v21 = v17;
        __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringfEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB15_fEE9from_iterINtNtNtB1Q_8adapters3map3MapINtNtNtB19_3vec9into_iter8IntoIterB15_ENCNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4d_10Bm25Search3new0EEB4f_(v12,v18);
        __RNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4_10Bm25Search16from_query_terms(&a0[0xb][8],v12,v9,v11);
        v59 = v69;
        *(char (*)[16])&a0[1][8] = *a3;
        *(unsigned long *)&a0[2][8] = *(unsigned long *)a3[1];
        *(unsigned long *)a0[3] = v8;
        *(unsigned long *)&a0[3][8] = v9;
        *(unsigned long *)a0[4] = v11;
        if (v69) {
          if (*(unsigned long *)&v70[8]) {
            v34 = &v14[1];
            v60 = *v14;
            v40 = CONCAT17(-(0 <= v60),CONCAT16(-('\0' <= (char)((unsigned long)v60 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v60 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v60 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v60 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v60 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v60 >> 8)),-('\0' <= (char)v60)))))))) & 0x8080808080808080;
            v48 = v14;
            v60 = *(unsigned long *)&v70[8];
            do {
              while (!v40) {
                v30 = &v34[1];
                v55 = *v34;
                v48 = &v48[-0x20];
                v40 = CONCAT17(-(0 <= v55),CONCAT16(-('\0' <= (char)((unsigned long)v55 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v55 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v55 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v55 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v55 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v55 >> 8)),-('\0' <= (char)v55)))))))) & 0x8080808080808080;
                v34 = v30;
              }
              v54 = (v40 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v40 >> 7 & 0xff00ff00ff00ff) << 8;
              v54 = (v54 & 0xffff0000ffff0000) >> 0x10 | (v54 & 0xffff0000ffff) << 0x10;
              v54 = LZCOUNT(v54 >> 0x20 | v54 << 0x20) & 0x78;
              v55 = *(long *)((long)v48 + v54 * -4 + -0x20);
              if (v55)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)((long)v48 + v54 * -4 + -0x18),v55,1);
              v40 = v40 - 1 & v40;
              v60 -= 1;
            } while (v60);
          }
          v60 = v59 * 0x21 + 0x29;
          if (v60) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&v14[v59 * -4 + -4],v60,8);
            return;
          }
          return;
        }
        return;
      }
      if (v65 != &a1[a2]) {
        v45 = v63;
        v47 = v65;
        do {
          v65 = &v47[1];
          v38 = *v47;
          if ((char)*v47 <= '\xff') {
            if (0xe0 <= v38) { // branch-flip
              v2 = v47[2] & 0x3f | (v47[1] & 0x3f) << 6;
              if (0xf0 <= v38) { // branch-flip
                v65 = &v47[4];
                v38 = v47[3] & 0x3f | v2 << 6 | (v38 & 7) << 0x12;
              }
              else {
                v65 = &v47[3];
                v38 = v2 | (v38 & 0x1f) << 0xc;
              }
            }
            else {
              v65 = &v47[2];
              v38 = v47[1] & 0x3f | (v38 & 0x1f) << 6;
            }
          }
          v63 = &v65[v45 - v47];
          if ((0x1a <= (v38 & 0xffffffdf) - 0x41 && 10 <= v38 - 0x30) && ((v38 <= 0xa9 || ((!(__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data10alphabetic11lookup_slow(v38) & 1) && ((v38 <= 0xb1 || (!__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data1n11lookup_slow(v38))))))))) {
            v36 = 0;
            v37 = 0;
            v60 = v45 - v44;
            v45 = v63;
            goto label_1038bacb8;
          }
          v45 = v63;
          v47 = v65;
        } while (v65 != &a1[a2]);
      }
      v36 = 1;
      v37 = 1;
      v65 = &a1[a2];
      v60 = a2 - (long)v44;
      v45 = v44;
label_1038bacb8:
      ;
    } while (!v60);
    __RNvMs3_NtCshxvaOLs88l5_5alloc3stre12to_lowercase(v12,&a1[(long)v44],v60);
    v8 = *(unsigned long *)&v12[8];
    __RNvNtCs5yj3heXl1W2_12delta_common4bm2513singular_word(v13,*(unsigned long *)&v12[8],*(unsigned long *)v83);
    if (*(unsigned long *)v12)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,*(unsigned long *)v12,1);
    __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringjNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryCs5yj3heXl1W2_12delta_common(v12,&v14,v13);
    v8 = *(unsigned long *)v12;
    v9 = *(unsigned long *)&v12[8];
    v34 = (long *)*(unsigned long *)&v12[8];
    if (*(unsigned long *)v12 != -1) {
      v54 = v84;
      v40 = v68;
      v11 = *(unsigned long *)v83;
      v10 = *(unsigned long *)&v83[8];
      if (v68 == v15)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsd3o7nXBhynO_6thread8ThreadIdE8grow_oneCs5yj3heXl1W2_12delta_common(&v15);
      v28 = (unsigned long *)(v67 + v40 * 0x30);
      *v28 = 0;
      v28[1] = 8;
      v28[2] = 0;
      v28[3] = 0;
      v28[4] = 8;
      v28[5] = 0;
      v68 = v40 + 1;
      v34 = *(long **)v10;
      v27 = *(unsigned long *)(v10 + 8);
      v32 = v27 & v54;
      v55 = *(long *)((long)v34 + v32);
      v33 = CONCAT17(-(v55 < 0),CONCAT16(-((char)((unsigned long)v55 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v55 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v55 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v55 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v55 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v55 >> 8) < '\0'),-((char)v55 < '\0'))))))));
      if (!v33) {
        v55 = 8;
        do {
          v32 = v32 + v55 & v27;
          v31 = *(long *)((long)v34 + v32);
          v33 = CONCAT17(-(v31 < 0),CONCAT16(-((char)((unsigned long)v31 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v31 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v31 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v31 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v31 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v31 >> 8) < '\0'),-((char)v31 < '\0'))))))));
          v55 += 8;
        } while (!v33);
      }
      v33 = (v33 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v33 & 0x5555555555555555) << 1;
      v33 = (v33 & 0xcccccccccccccccc) >> 2 | (v33 & 0x3333333333333333) << 2;
      v33 = (v33 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v33 & 0xf0f0f0f0f0f0f0f) << 4;
      v33 = (v33 & 0xff00ff00ff00ff00) >> 8 | (v33 & 0xff00ff00ff00ff) << 8;
      v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
      v33 = v32 + ((unsigned long)LZCOUNT(v33 >> 0x20 | v33 << 0x20) >> 3) & v27;
      v32 = ((char *)v34)[v33];
      if ('\0' <= ((char *)v34)[v33]) {
        v55 = *v34;
        v32 = CONCAT17(-(v55 < 0),CONCAT16(-((char)((unsigned long)v55 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v55 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v55 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v55 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v55 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v55 >> 8) < '\0'),-((char)v55 < '\0'))))))));
        v32 = (v32 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v32 & 0x5555555555555555) << 1;
        v32 = (v32 & 0xcccccccccccccccc) >> 2 | (v32 & 0x3333333333333333) << 2;
        v32 = (v32 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v32 & 0xf0f0f0f0f0f0f0f) << 4;
        v32 = (v32 & 0xff00ff00ff00ff00) >> 8 | (v32 & 0xff00ff00ff00ff) << 8;
        v32 = (v32 & 0xffff0000ffff0000) >> 0x10 | (v32 & 0xffff0000ffff) << 0x10;
        v33 = (unsigned long)LZCOUNT(v32 >> 0x20 | v32 << 0x20) >> 3;
        v32 = ((unsigned char *)v34)[v33];
      }
      v4 = v54 >> 0x38;
      ((unsigned char *)v34)[v33] = v4 >> 1;
      ((unsigned char *)v34)[(v33 - 8 & v27) + 8] = v4 >> 1;
      v34 = &v34[v33 * -4];
      v34[-4] = v8;
      v34[-3] = v9;
      v34[-2] = v11;
      v34[-1] = v40;
      *(long *)v56 = *(long *)(v10 + 0x10) - (v32 & 1);
      *(long *)&v56[8] = *(long *)(v10 + 0x18) + 1;
      *(char (*)[16])(v10 + 0x10) = *(unsigned __int128 *)v56;
    }
    v40 = v34[-1];
    __RNvNtCs5yj3heXl1W2_12delta_common4bm2516identifier_words(&v16,&a1[(long)v44],v60);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v64 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
    if (v64) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v23 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
      if (!v23) goto label_1038bb9bc;
      v60 = v74;
      v55 = v73;
      if (!v74)
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109709ec0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,v73);
      *v23 = *(unsigned __int128 *)v12;
      *(unsigned long *)v23[1] = *(unsigned long *)v83;
      *v64 = 1;
      v64[1] = (long)v23;
      v64[2] = 1;
      v19 = 1;
      v75 = v64;
      v76 = 1;
      if (v60 != 1) { // branch-flip
        if (v22->field_0x10 != '\x01') { // branch-flip
          *(unsigned __int128 *)v5 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v85 = SUB168(*(unsigned __int128 *)v5,8);
          v84 = SUB168(*(unsigned __int128 *)v5,0);
          v22->field_0x8 = v85;
          v22->field_0x10 = 1;
        }
        else {
          v84 = v22->field_0x0;
          v85 = v22->field_0x8;
        }
        v22->field_0x0 = v84 + 1;
        *(unsigned long *)&v12[8] = v59;
        *(unsigned long *)v12 = (unsigned long)v48;
        memcpy(&v83,&v61,0x10);
        *(unsigned long *)&v18[8] = v55 + v60 * 0x18;
        *(unsigned long *)v18 = (long *)(v55 + 0x18);
        *(unsigned long *)v21 = (unsigned long)v12;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtB1W_6filter6FilterINtNtNtB20_5slice4iter4IterB11_ENCNvMs0_NtCs5yj3heXl1W2_12delta_common4bm25NtB3M_17GroupedBm25Search3news_0EEE9from_iterB3O_(&v17,v18);
        v31 = v76;
        if (v76 == v19)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_3vec3VecNtNtB7_6string6StringEE8grow_oneCs43gzWtAWN6D_13language_core(&v19);
        *(unsigned long *)&v6[8] = v79;
        *(unsigned long *)v6 = v17;
        *(char (*)[16])&v75[v31 * 3] = *(unsigned __int128 *)v6;
        *(long *)((char (*)[16])&v75[v31 * 3])[1] = v80;
        v76 = v31 + 1;
        v8 = *(unsigned long *)&v12[8];
        if (*(unsigned long *)&v12[8]) {
          if (*(unsigned long *)&v83[8]) {
            v30 = (long *)(*(unsigned long *)v12 + 8);
            v31 = *(long *)*(unsigned long *)v12;
            v54 = CONCAT17(-(0 <= v31),CONCAT16(-('\0' <= (char)((unsigned long)v31 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v31 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v31 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v31 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v31 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v31 >> 8)),-('\0' <= (char)v31)))))))) & 0x8080808080808080;
            v34 = (long *)*(unsigned long *)v12;
            v31 = *(unsigned long *)&v83[8];
            do {
              while (!v54) {
                v41 = &v30[1];
                v43 = *v30;
                v34 = &v34[-0x18];
                v54 = CONCAT17(-(0 <= v43),CONCAT16(-('\0' <= (char)((unsigned long)v43 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v43 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v43 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v43 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v43 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v43 >> 8)),-('\0' <= (char)v43)))))))) & 0x8080808080808080;
                v30 = v41;
              }
              v27 = (v54 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v54 >> 7 & 0xff00ff00ff00ff) << 8;
              v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
              v3 = (unsigned long)LZCOUNT(v27 >> 0x20 | v27 << 0x20) >> 3;
              if (v34[-v3 * 3L + -3])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34[-v3 * 3L + -2],v34[-v3 * 3L + -3],1);
              v54 = v54 - 1 & v54;
              v31 -= 1;
            } while (v31);
          }
          v31 = v8 * 0x19 + 0x21;
          if (v31)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v12 + v8 * -0x18 + -0x18,v31,8);
        }
        v62 = v19;
        v66 = &v75[v76 * 3];
        v64 = v75;
        v34 = v75;
        if (!v76) {
label_1038bb478:
          if ((long)v66 - (long)v34) {
            v31 = 0;
            do {
              v30 = &v34[v31 * 3];
              v43 = v30[2];
              if (v43) {
                v28 = (unsigned long *)(v30[1] + 8);
                do {
                  if (v28[-1])
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v28,v28[-1],1);
                  v28 = &v28[3];
                  v43 -= 1;
                } while (v43);
              }
              if (*v30)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30[1],*v30 * 0x18,8);
              v31 += 1;
            } while (v31 != ((unsigned long)((long)v66 - (long)v34) >> 3) * -0x5555555555555555);
          }
          if (v62)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v62 * 0x18,8);
          v28 = (unsigned long *)(v55 + 8);
          do {
            if (v28[-1])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v28,v28[-1],1);
            v28 = &v28[3];
            v60 -= 1;
          } while (v60);
          if (v16)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v16 * 0x18,8);
          v36 = v37;
          goto label_1038babcc;
        }
      }
      else {
        v66 = &v64[3];
        v62 = 1;
      }
      v30 = v64;
label_1038bb014:
      v34 = &v30[3];
      v31 = *v30;
      if (v31 != -1) {
        v43 = v30[1];
        v39 = v30[2];
        if (v22->field_0x10 != '\x01') { // branch-flip
          *(unsigned __int128 *)v5 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v85 = SUB168(*(unsigned __int128 *)v5,8);
          v84 = SUB168(*(unsigned __int128 *)v5,0);
          v22->field_0x8 = v85;
          v22->field_0x10 = 1;
        }
        else {
          v84 = v22->field_0x0;
          v85 = v22->field_0x8;
        }
        v22->field_0x0 = v84 + 1;
        *(unsigned long *)&v12[8] = v59;
        *(unsigned long *)v12 = (unsigned long)v48;
        memcpy(&v83,&v61,0x10);
        *(unsigned long *)&v18[8] = v43 + v39 * 0x18;
        *(unsigned long *)v18 = (long *)v43;
        *(unsigned long *)v21 = (unsigned long)v12;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1W_3map3MapINtNtNtB20_5slice4iter4IterB11_ENCNvMs0_NtCs5yj3heXl1W2_12delta_common4bm25NtB3G_17GroupedBm25Search3news0_0ENCB3A_s1_0EE9from_iterB3I_(&v20,v18);
        v54 = v68;
        if (v40 < v68) {
          v51 = (unsigned long *)(v67 + v40 * 0x30);
          v27 = v51[1];
          v32 = v51[2];
          if (v32) {
            v33 = v27 + v32 * 0x18;
            if (v39) { // branch-flip
              v29 = v27;
              do {
                if (*(long *)(v29 + 0x10) == v39) {
                  v50 = (unsigned long *)(*(long *)(v29 + 8) + 0x10);
                  v52 = (unsigned long *)(v43 + 0x10);
                  v57 = v39;
                  while ((v26 = *v50, v26 == *v52 && (v25 = (void *)v52[-1], v24 = (void *)v50[-1], !memcmp(v24,v25,v26)))) {
                    v52 = &v52[3];
                    v50 = &v50[3];
                    v57 -= 1;
                    if (!v57) goto label_1038bb110;
                  }
                }
                v29 += 0x18;
              } while (v29 != v33);
            }
            else {
              v26 = v32 & 3;
              v29 = v27;
              if (v26) {
                do {
                  if (!*(long *)(v29 + 0x10)) goto label_1038bb110;
                  v29 += 0x18;
                  v26 -= 1;
                } while (v26);
              }
              if (3 <= (v32 - 1 & 0x1fffffffffffffff)) {
                do {
                  if ((((!*(long *)(v29 + 0x10)) || (!*(long *)(v29 + 0x28))) || (!*(long *)(v29 + 0x40))) || (!*(long *)(v29 + 0x58))) goto label_1038bb110;
                  v29 += 0x60;
                } while (v29 != v33);
              }
            }
          }
          if (v32 == *v51) {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_3vec3VecNtNtB7_6string6StringEE8grow_oneCs43gzWtAWN6D_13language_core(v51);
            v27 = v51[1];
          }
          v36 = 0;
          v30 = (long *)(v27 + v32 * 0x18);
          *v30 = v31;
          v30[1] = v43;
          v30[2] = v39;
          v51[2] = v32 + 1;
          v54 = v68;
          goto label_1038bb188;
        }
        v40 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v68,0x109709ed8);
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v54,0x109709ef0); // return-dupe
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109709ec0);
      }
      goto label_1038bb478;
    }
label_1038bb9bc:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
label_1038bb9c8:
    v61 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v72 = SUB168(v61,8);
    v71 = SUB168(v61,0);
    v22->field_0x8 = v72;
    v22->field_0x10 = 1;
  }
label_1038bb110:
  v36 = 1;
label_1038bb188:
  v57 = v78;
  v58 = v77;
  if (v54 <= v40) {
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v40,v54,0x109709ef0);
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109709ec0);
  }
  v1 = v67 + v40 * 0x30;
  v42 = *(long *)(v1 + 0x20);
  v54 = *(unsigned long *)(v1 + 0x28);
  if (v54) {
    v35 = v42 + v54 * 0x18;
    if (v78) { // branch-flip
      v46 = v42;
      do {
        if (*(long *)(v46 + 0x10) == v57) {
          v51 = (unsigned long *)(*(long *)(v46 + 8) + 0x10);
          v50 = (unsigned long *)(v58 + 0x10);
          v53 = v57;
          while ((v27 = *v51, v27 == *v50 && (v25 = (void *)v50[-1], v24 = (void *)v51[-1], !memcmp(v24,v25,v27)))) {
            v50 = &v50[3];
            v51 = &v51[3];
            v53 -= 1;
            if (!v53) {
              v28 = (unsigned long *)(v58 + 8);
              do {
                if (v28[-1])
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v28,v28[-1],1);
                v28 = &v28[3];
                v57 -= 1;
              } while (v57);
              goto label_1038bb338;
            }
          }
        }
        v46 += 0x18;
      } while (v46 != v35);
    }
    else {
      v27 = v54 & 3;
      v57 = v42;
      if (v27) {
        do {
          if (!*(long *)(v57 + 0x10)) goto label_1038bb338;
          v57 += 0x18;
          v27 -= 1;
        } while (v27);
      }
      if (3 <= (v54 - 1 & 0x1fffffffffffffff)) {
        do {
          if (((!*(long *)(v57 + 0x10)) || (!*(long *)(v57 + 0x28))) || ((!*(long *)(v57 + 0x40) || (!*(long *)(v57 + 0x58))))) goto label_1038bb338;
          v57 += 0x60;
        } while (v57 != v35);
      }
    }
  }
  if (v54 == *(unsigned long *)(v1 + 0x18)) {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_3vec3VecNtNtB7_6string6StringEE8grow_oneCs43gzWtAWN6D_13language_core((unsigned long *)(v1 + 0x18));
    v42 = *(long *)(v1 + 0x20);
  }
  v30 = (long *)(v42 + v54 * 0x18);
  *v30 = v20;
  v30[1] = v77;
  v30[2] = v78;
  *(unsigned long *)(v1 + 0x28) = v54 + 1;
label_1038bb358:
  v8 = *(unsigned long *)&v12[8];
  if (*(unsigned long *)&v12[8]) {
    if (*(unsigned long *)&v83[8]) {
      v41 = (long *)(*(unsigned long *)v12 + 8);
      v57 = *(long *)*(unsigned long *)v12;
      v54 = CONCAT17(-(0 <= v57),CONCAT16(-('\0' <= (char)((unsigned long)v57 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v57 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v57 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v57 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v57 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v57 >> 8)),-('\0' <= (char)v57)))))))) & 0x8080808080808080;
      v30 = (long *)*(unsigned long *)v12;
      v57 = *(unsigned long *)&v83[8];
      do {
        while (!v54) {
          v49 = &v41[1];
          v58 = *v41;
          v30 = &v30[-0x18];
          v54 = CONCAT17(-(0 <= v58),CONCAT16(-('\0' <= (char)((unsigned long)v58 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v58 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v58 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v58 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v58 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v58 >> 8)),-('\0' <= (char)v58)))))))) & 0x8080808080808080;
          v41 = v49;
        }
        v27 = (v54 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v54 >> 7 & 0xff00ff00ff00ff) << 8;
        v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
        v3 = (unsigned long)LZCOUNT(v27 >> 0x20 | v27 << 0x20) >> 3;
        if (v30[-v3 * 3L + -3])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30[-v3 * 3L + -2],v30[-v3 * 3L + -3],1);
        v54 = v54 - 1 & v54;
        v57 -= 1;
      } while (v57);
    }
    v57 = v8 * 0x19 + 0x21;
    if (v57)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v12 + v8 * -0x18 + -0x18,v57,8);
  }
  if (v36) {
    if (v39) {
      v28 = (unsigned long *)(v43 + 8);
      do {
        if (v28[-1])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v28,v28[-1],1);
        v28 = &v28[3];
        v39 -= 1;
      } while (v39);
    }
    if (v31)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v31 * 0x18,8);
  }
  v30 = v34;
  if (v34 == v66) goto label_1038bb478;
  goto label_1038bb014;
label_1038bb338:
  if (v20)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v20 * 0x18,8);
  goto label_1038bb358;
}
