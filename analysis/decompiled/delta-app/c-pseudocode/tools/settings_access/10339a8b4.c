// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::settings_access::apply_settings_edit
// Address: 0x10339a8b4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsjRfj4QlNGuc_5tools15settings_access19apply_settings_edit(struct_129 *a0,unsigned long *a1,struct_75 *a2) // ite-dedupe
{
  unsigned int v1; // w11
  char v2 [16]; // q0 | stack - 0x1c0 | stack - 0x1c8
  unsigned long v3; // x1 | x21
  unsigned char *v4; // x0
  long v5; // x19
  char v6 [16]; // q0 | stack - 0x11f | stack - 0x120 | stack - 0x127 | stack - 0x128 | stack - 0x1e8
  char v7 [16]; // q0 | stack - 0x10f | stack - 0x110 | stack - 0x117 | stack - 0x118 | stack - 0x170
  char v8 [16]; // q0 | stack - 0x100 | stack - 0x107 | stack - 0x108 | stack - 0x1d0 | stack - 0xb8 | x1:x0
  char v9 [16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xa8 | stack - 0xe7 | stack - 0xe8 | stack - 0xef | stack - 0xf0 | x1 | x24 | x8
  char v10; // stack - 0xe0
  undefined7 v11; // stack - 0xdf
  unsigned long v12; // d0 | stack - 0x140 | stack - 0xf0 | x0 | x1 | x10 | x22 | x8
  char v13; // stack - 0x1d0 | w8
  unsigned long v14; // d1 | stack - 0x1d8
  unsigned char v15; // stack - 0xf0 | w8
  long v16; // stack - 0xa8 | x8
  unsigned long v17; // d0 | stack - 0x140 | stack - 0x180 | stack - 0x190 | x1 | x10 | x25 | x8
  char v18 [8]; // stack - 0x1f0
  struct_130 *v19; // x0 | x23
  long v20; // stack - 0x108 | x0 | x8 | x9
  void *v21; // stack - 0x188 | stack - 0x88 | x0 | x25 | x26
  void *v22; // stack - 0x188 | x0 | x23 | x26 | x9
  unsigned long v23; // x1
  unsigned char v24; // w8
  char v25; // w25 | w8
  unsigned long v26; // stack - 0x140 | stack - 0x190 | stack - 0x90 | x1 | x22 | x24 | x8
  unsigned char *v27; // x8
  unsigned char *v28; // x0 | x8
  unsigned long *v29; // x8
  unsigned long v30; // x8
  unsigned long v31; // x0 | x1 | x10 | x25 | x8 | x9
  unsigned long v32; // stack - 0x140 | stack - 0x180 | stack - 0x190 | x22 | x25 | x8 | x9
  unsigned long *v33; // x0 | x21
  unsigned long v34; // stack - 0x80 | x22 | x23 | x8 | x9
  unsigned long v35; // stack - 0x180 | x0 | x25 | x8
  void *v36; // stack - 0x1f8 | x0 | x26
  undefined7 v37; // stack - 0x1cf
  unsigned long v38; // stack - 0x1c8
  unsigned long v39; // stack - 0x1c0
  unsigned long v40; // d0 | stack - 0x1b8
  unsigned long v41; // q0 | stack - 0x1b0
  unsigned long v42; // d1 | stack - 0x1a8
  unsigned long v43; // q1 | stack - 0x1a0
  unsigned long v44; // stack - 0x198 | x8
  void *v45; // q0 | stack - 0x188 | x0 | x1 | x26 | x9
  unsigned long v46; // d1 | stack - 0x180 | x2 | x25 | x8
  unsigned long v47; // q1 | stack - 0x178
  unsigned long v48; // d1 | stack - 0x160
  unsigned long v49; // q1 | stack - 0x100 | stack - 0x158
  unsigned long v50; // stack - 0x150 | stack - 0xf8 | x8
  char v51; // stack - 0x138 | w9
  undefined7 v52; // stack - 0x137
  char v53; // stack - 0x130 | w8
  undefined7 v54; // stack - 0x12f
  char v55; // stack - 0x128
  undefined7 v56; // stack - 0x127
  char v57; // stack - 0x120
  undefined7 v58; // stack - 0x11f
  char v59; // stack - 0x118
  undefined7 v60; // stack - 0x117
  char v61; // stack - 0x110
  undefined7 v62; // stack - 0x10f
  char v63; // stack - 0x108
  undefined7 v64; // stack - 0x107
  unsigned long v65; // q1 | stack - 0x100 | x1 | x8 | x9
  unsigned long v66; // stack - 0xf8 | x8
  undefined7 v67; // stack - 0xef
  char v68; // stack - 0x138 | stack - 0xe8 | w9
  undefined7 v69; // stack - 0x137 | stack - 0xe7
  char v70; // stack - 0x130 | stack - 0xe0
  undefined7 v71; // stack - 0x12f | stack - 0xdf
  char v72; // stack - 0x128 | stack - 0xd8
  unsigned long v73; // d0 | stack - 0xd7
  unsigned long v74; // q0 | stack - 0xcf
  unsigned long v75; // d0 | stack - 0xc7
  undefined7 v76; // stack - 0x10f | stack - 0xbf
  char v77; // stack - 0x108 | stack - 0xb8
  char v78 [15]; // stack - 0xb7
  unsigned long v79; // stack - 0xa0
  unsigned long v80; // stack - 0x98 | x8
  unsigned long v81; // stack - 0x80 | stack - 0x98 | x8
  
  v34 = a2->field_0x0;
  v26 = v34 ^ 0x8000000000000000;
  if (0 <= (long)v34)
    v26 = 4;
  if ((v26 & 0xfffffffffffffffe) != 2) {
    *(char *)&a0->field_0x8 = 0;
label_10339a928:
    a0->field_0x0 = 0xffffffffffffffff;
    return;
  }
  __RNvNtCsdoEQe1Fic8n_7jsonptr7pointer8validate(&v12,a2->field_0x10,a2->field_0x18);
  if (v53 != '\xff') {
    *(char *)&a0->field_0x8 = 1;
    goto label_10339a928;
  }
  __RNvMs0_NtCsdoEQe1Fic8n_7jsonptr7pointerNtB5_7Pointer10split_back(&v12,v12,CONCAT71(v52,v51));
  v32 = v12;
  v5 = CONCAT71(v54,v53);
  if (v5 == -2) {
    *(char *)&a0->field_0x8 = 3;
    goto label_10339a928;
  }
  v35 = 0x8000000000000002;
  v3 = CONCAT71(v52,v51);
  memcpy(&v6[1],&v56,7);
  v6[0] = v55;
  v6[8] = v57;
  memcpy(&v6[9],&v58,7);
  v31 = *a1 ^ 0x8000000000000000;
  if (0 <= (long)*a1)
    v31 = 5;
  if (3 <= (long)v31) { // branch-flip
    if (v31 != 3) { // branch-flip
      if (v31 != 4) // branch-flip
        __RNvXNtCsdUSM20XaA0S_8indexmap3mapINtB2_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(&v14,a1);
      else {
        __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsjRfj4QlNGuc_5tools(&v13,&a1[1]);
        v14 = 0x8000000000000004;
      }
    }
    else {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v13,&a1[1]);
      v14 = 0x8000000000000003;
    }
  }
  else if (v31) { // branch-flip
    if (v31 != 1) { // branch-flip
      *(unsigned __int128 *)v8 = *(char (*)[16])&a1[1];
      v38 = SUB168(*(unsigned __int128 *)v8,8);
      v37 = SUB167(*(unsigned __int128 *)v8,1);
      v13 = SUB161(*(unsigned __int128 *)v8,0);
      v14 = 0x8000000000000002;
    }
    else {
      v13 = *(char *)&a1[1];
      v14 = 0x8000000000000001;
    }
  }
  else {
    v14 = 0x8000000000000000;
  }
  if (v34 != 0x8000000000000002) { // branch-flip
    __RNvXs_NtNtCsdoEQe1Fic8n_7jsonptr7resolve4jsonNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB6_10ResolveMut11resolve_mut(&v12,&v14,v32,v3);
    if (v12 == 0xffffffffffffffff) {
      v33 = (unsigned long *)CONCAT71(v52,v51);
      goto label_10339ad58;
    }
    if (1 <= (long)v12)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v52,v51),v12,1);
label_10339aaa8:
    v25 = 4;
label_10339ae88:
    *(char *)&a0->field_0x8 = v25;
label_10339ae8c:
    a0->field_0x0 = 0xffffffffffffffff;
  }
  else {
    __RNvMs0_NtCsdoEQe1Fic8n_7jsonptr7pointerNtB5_7Pointer6tokens(&v15,v32,v3);
    __RNvXs4_NtCsdoEQe1Fic8n_7jsonptr5tokenNtB5_6TokensNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&v16,&v15);
    if (v16 != -2) { // branch-flip
      v19 = (struct_130 *)(*dat_1099fcff8)();
      v33 = &v14;
      v34 = 10;
      do {
        *(unsigned long *)&v9[8] = v79;
        *(unsigned long *)v9 = v16;
        v81 = v80;
        v32 = *v33 ^ 0x8000000000000000;
        v25 = 5;
        if (0 <= (long)*v33)
          v32 = 5;
        if (v32 != 5) {
          if (v32 == 4) {
            __RNvMNtCsdoEQe1Fic8n_7jsonptr5tokenNtB2_5Token7decoded(&v12,v9);
            v4 = (unsigned char *)CONCAT71(v52,v51);
            v20 = CONCAT71(v54,v53);
            if (v20 != 1) { // branch-flip
              if (!v20) goto label_10339ae04;
              v24 = *v4;
              v35 = 0;
label_10339abdc:
              v28 = v4;
              if (v24 == 0x2b)
                v28 = &v4[1];
              v32 = v20 - (unsigned long)(v24 == 0x2b);
              if (0x11 <= v32) { // branch-flip
                while (v32) {
                  if (SUB168(ZEXT816(v35) * ZEXT816(10),8)) goto label_10339ae04;
                  v31 = v35 * 10;
                  v27 = &v28[1];
                  v1 = (unsigned int)*v28 - 0x30;
                  v35 = v31 + v1;
                  if ((9 < v1) || (v32 = v32 - 1, v28 = v27, CARRY8(v31,(unsigned long)v1))) goto label_10339ae04;
                }
              }
              else {
                while (v32) {
                  v27 = &v28[1];
                  if (9 < (unsigned int)*v28 - 0x30) goto label_10339ae04;
                  v35 = v35 * 10 + ((unsigned int)*v28 - 0x30);
                  v32 -= 1;
                  v28 = v27;
                }
              }
              if (1 <= (long)v12)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v12,1);
              if (v35 < v33[3]) {
                v33 = (unsigned long *)(v33[2] + v35 * 0x48);
                goto label_10339acdc;
              }
            }
            else {
              v24 = *v4;
              if ((v24 != 0x2b) && (v24 != 0x2d)) goto label_10339ac48;
label_10339ae04:
              if (1 <= (long)v12)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v12,1);
            }
            v25 = 4;
          }
          if (*(unsigned long *)v9 != -1 && *(unsigned long *)v9)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v9[8],*(unsigned long *)v9,1);
          *(char *)&a0->field_0x8 = v25;
          goto label_10339ae8c;
        }
        __RNvMNtCsdoEQe1Fic8n_7jsonptr5tokenNtB2_5Token7decoded(&v12,v9);
        v22 = (void *)CONCAT71(v52,v51);
        v35 = CONCAT71(v54,v53);
        v32 = v12;
        v21 = v22;
        if (v12 == 0xffffffffffffffff) {
          if (v54 < 0) {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v36);
            goto label_10339af3c;
          }
          if (v35) { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v21 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v35,1);
            if (!v21) {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v35); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            memcpy(v21,v22,v35);
            v36 = v21;
            v32 = v35;
          }
          else {
            v32 = 0;
            v21 = (void *)0x1;
            v36 = (void *)0x1;
          }
        }
        v17 = v32;
        v45 = v21;
        v46 = v35;
        __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE5entryCsjRfj4QlNGuc_5tools(&v12,v33,&v17);
        v22 = (void *)CONCAT71(v52,v51);
        v32 = CONCAT71(v54,v53);
        if (v12 != 0xffffffffffffffff) { // branch-flip
          v31 = CONCAT71(v56,v55);
          v3 = CONCAT71(v58,v57);
          v17 = v12;
          v45 = v22;
          v46 = v32;
          if (v19->field_0x10 != '\x01') { // branch-flip
            *(unsigned __int128 *)v8 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys(v31,v3);
            v65 = SUB168(*(unsigned __int128 *)v8,8);
            v20 = SUB168(*(unsigned __int128 *)v8,0);
            v19->field_0x8 = v65;
            v19->field_0x10 = 1;
            v35 = v31;
          }
          else {
            v20 = v19->field_0x0;
            v65 = v19->field_0x8;
          }
          v19->field_0x0 = v20 + 1;
          v12 = 0;
          v52 = 0;
          v51 = 8;
          v58 = SUB167(dat_10969cce8,9);
          v57 = SUB161(dat_10969cce8,8);
          v56 = SUB167(dat_10969cce8,1);
          v55 = SUB161(dat_10969cce8,0);
          v62 = SUB167(dat_10969ccf8,9);
          v61 = SUB161(dat_10969ccf8,8);
          v60 = SUB167(dat_10969ccf8,1);
          v59 = SUB161(dat_10969ccf8,0);
          v54 = 0;
          v53 = '\0';
          v64 = (undefined7)((unsigned long)v20 >> 8);
          v63 = (char)v20;
          v20 = __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE13insert_uniqueCsjRfj4QlNGuc_5tools(v31,v3,&v17,&v12);
        }
        else {
          v31 = ((unsigned long *)v22)[2];
          if (v31 <= v32) {
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v32,v31,0x10969cd08); // return-dupe
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v35);
          }
          v20 = ((long *)v22)[1] + v32 * 0x68;
        }
        v33 = (unsigned long *)(v20 + 0x18);
label_10339acdc:
        if ((*(unsigned long *)v9 != -1) && (*(unsigned long *)v9))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v9[8],*(unsigned long *)v9,1);
        __RNvXs4_NtCsdoEQe1Fic8n_7jsonptr5tokenNtB5_6TokensNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&v16,&v15);
      } while (v16 != -2);
    }
    else {
      v33 = &v14;
    }
label_10339ad58:
    v34 = *v33 ^ 0x8000000000000000;
    if (0 <= (long)*v33)
      v34 = 5;
    if (v34 != 4) {
      if (v34 == 5) {
        if (v26 != 2) { // branch-flip
          if (v26 != 3) {
            __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("internal error: entered unreachable codeopinternally tagged enum DeltaSettingsRequestschemagetsetunsetimportfield index 0 <= i < 0field index 0 <= i < 1struct variant DeltaSettingsRequest::Get with 1 elementvaluefield index 0 <= i < 2struct variant DeltaSettingsRequest::Set with 2 elementsstruct variant DeltaSettingsRequest::Unset with 1 elementfrom_filekeyfield index 0 <= i < 5struct variant DeltaSettingsRequest::Import with 5 elementsMapAccess::next_value called before next_key",0x28,0x10969b518);
            goto label_10339b134;
          }
          __RNvMNtCsdoEQe1Fic8n_7jsonptr5tokenNtB2_5Token7decoded(&v17,v18);
          __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeeECsjRfj4QlNGuc_5tools(&v12,v33,v45,v46);
          if (v12 == 0xffffffffffffffff) {
            *(char *)&a0->field_0x8 = 4;
            a0->field_0x0 = 0xffffffffffffffff;
            if (1 <= (long)v17) {
              v22 = v45;
              v26 = v17;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v26,1); // crossjump-dupe
            }
            goto label_10339ae94;
          }
          v70 = v53;
          v69 = v52;
          v72 = v55;
          v71 = v54;
          v73 = CONCAT17(v57,v56);
          v74 = CONCAT17(v59,v58);
          v75 = CONCAT17(v61,v60);
          v76 = v62;
          memcpy(&v8[1],&v64,7);
          v8[0] = v63;
          *(unsigned long *)&v8[8] = v65;
          v78._0_15_ = SUB1615(*(unsigned __int128 *)v8,1);
          v77 = v63;
          v67 = (undefined7)(v12 >> 8);
          v15 = v12;
          v68 = v51;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(&v15);
          if (1 <= (long)v17)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v17,1);
        }
        else {
          __RNvMNtCsdoEQe1Fic8n_7jsonptr5tokenNtB2_5Token7decoded(&v15,v18);
          v11 = v71;
          v10 = v70;
          if (CONCAT71(v67,v15) != -1) { // branch-flip
            memcpy(&v9[1],&v67,7);
            v9[0] = v15;
            v9[8] = v68;
            memcpy(&v9[9],&v69,7);
          }
          else {
            v22 = (void *)CONCAT71(v69,v68);
            v34 = CONCAT71(v71,v70);
            __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCsjRfj4QlNGuc_5tools(&v12,v34,0,1,1);
            v26 = CONCAT71(v52,v51);
            if (v12 == 1) goto label_10339b14c;
            v21 = (void *)CONCAT71(v54,v53);
            if (v34)
              memcpy(v21,v22,v34);
            *(unsigned long *)&v9[8] = (unsigned long)v21;
            *(unsigned long *)v9 = v26;
          }
          v81 = CONCAT71(v11,v10);
          __RNvXs3_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v15,&a2[1]);
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsjRfj4QlNGuc_5tools(&v12,v33,v9,&v15);
          v17 = CONCAT71(v52,v51);
          v45 = (void *)CONCAT71(v54,v53);
          v46 = CONCAT71(v56,v55);
          v47 = CONCAT71(v58,v57);
          memcpy(&v7[1],&v60,7);
          v7[0] = v59;
          v7[8] = v61;
          memcpy(&v7[9],&v62,7);
          v48 = CONCAT71(v64,v63);
          v49 = v65;
          v50 = v66;
          if (v17 != 0xffffffffffffffff) {
            v33 = &v17;
label_10339b044:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(v33);
          }
        }
        goto label_10339b048;
      }
      v25 = 5;
      goto label_10339ae88;
    }
    __RNvMNtCsdoEQe1Fic8n_7jsonptr5tokenNtB2_5Token7decoded(&v12,v18);
    v22 = (void *)CONCAT71(v52,v51);
    __RNvMsv_NtCs8Mbv00yxnRz_4core3numj16from_ascii_radix(&v15,v22,CONCAT71(v54,v53));
    if (!(v15 & 1)) {
      v34 = CONCAT71(v69,v68);
      if (1 <= (long)v12)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v12,1);
      if (v26 == 2) {
label_10339af3c:
        if (v34 != v33[3]) { // branch-flip
          __RNvXs3_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v12,&a2[1]);
          if (v33[3] <= v34) {
            *(char *)&a0->field_0x8 = 4;
            a0->field_0x0 = 0xffffffffffffffff;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(&v12);
            goto label_10339ae94;
          }
          v33 = (unsigned long *)(v33[2] + v34 * 0x48);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(v33);
          v33[2] = CONCAT71(v54,v53);
          v33[3] = CONCAT71(v56,v55);
          v33[4] = CONCAT71(v58,v57);
          v33[5] = CONCAT71(v60,v59);
          v33[6] = CONCAT71(v62,v61);
          v33[7] = CONCAT71(v64,v63);
          v33[8] = v65;
          *v33 = v12;
          v33[1] = CONCAT71(v52,v51);
        }
        else {
          __RNvXs3_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v12,&a2[1]);
          v26 = v33[3];
          if (v26 == v33[1])
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsiplOEWqr4uH_10serde_json5value5ValueE8grow_oneBQ_(&v33[1]);
          v29 = (unsigned long *)(v33[2] + v26 * 0x48);
          v29[2] = CONCAT71(v54,v53);
          v29[3] = CONCAT71(v56,v55);
          v29[4] = CONCAT71(v58,v57);
          v29[5] = CONCAT71(v60,v59);
          v29[6] = CONCAT71(v62,v61);
          v29[7] = CONCAT71(v64,v63);
          v29[8] = v65;
          *v29 = v12;
          v29[1] = CONCAT71(v52,v51);
          v33[3] = v26 + 1;
        }
label_10339b048:
        a0->field_0x20 = v40;
        a0->field_0x28 = v41;
        a0->field_0x30 = v42;
        a0->field_0x38 = v43;
        a0->field_0x40 = v44;
        *(unsigned long *)&v2[8] = v39;
        *(unsigned long *)v2 = v38;
        a0->field_0x0 = v14;
        a0->field_0x8 = CONCAT71(v37,v13);
        *&a0->field_0x10 = *(unsigned __int128 *)v2;
        if (v5 < 1)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v6,v5,1); // return-dupe
        return;
      }
      if (v26 != 3) {
label_10339b134:
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("internal error: entered unreachable codeopinternally tagged enum DeltaSettingsRequestschemagetsetunsetimportfield index 0 <= i < 0field index 0 <= i < 1struct variant DeltaSettingsRequest::Get with 1 elementvaluefield index 0 <= i < 2struct variant DeltaSettingsRequest::Set with 2 elementsstruct variant DeltaSettingsRequest::Unset with 1 elementfrom_filekeyfield index 0 <= i < 5struct variant DeltaSettingsRequest::Import with 5 elementsMapAccess::next_value called before next_key",0x28,0x10969b500);
label_10339b14c:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v26,CONCAT71(v54,v53));
        v31 = v23;
        v32 = v30;
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v32,v31,0x10969cd08);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v35);
      }
      if (v34 < v33[3]) {
        __RNvMs_NtCshxvaOLs88l5_5alloc3vecINtB4_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueE6removeCsjRfj4QlNGuc_5tools(&v12,&v33[1],v34,0x10969b4e8);
        v33 = &v12;
        goto label_10339b044;
      }
      goto label_10339aaa8;
    }
    *(char *)&a0->field_0x8 = 4;
    a0->field_0x0 = 0xffffffffffffffff;
    if (1 <= (long)v12) {
      v26 = v12;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v26,1);
    }
  }
label_10339ae94:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsjRfj4QlNGuc_5tools(&v14);
  if (v5 == -1)
    return;
  if (!v5)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v6,v5,1);
  return;
}
