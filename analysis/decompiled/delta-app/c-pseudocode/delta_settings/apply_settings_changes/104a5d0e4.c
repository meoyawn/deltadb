// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::apply_settings_changes
// Address: 0x104a5d0e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(struct_74 *a0,long *a1,struct_75 *a2) // return-dupe x4
{
  long v1; // x8
  char v2 [16]; // q0 | stack - 0x137 | stack - 0x138 | stack - 0x140 | stack - 0xb0 | x1:x0 | x8
  char v3; // ram 0x109874ff9
  char v4; // ram 0x109874ffa
  char v5; // ram 0x109874ffb
  char v6; // ram 0x109874ffc
  char v7; // ram 0x109874ffd
  char v8; // ram 0x109874ffe
  char v9; // ram 0x109874fff
  long v10; // d0 | d1 | stack - 0x140 | stack - 0xb0 | x8
  long v11; // d0 | stack - 0x140 | stack - 0xb0 | x8
  char v12 [16]; // q0 | stack - 0x158
  char v13 [16]; // q0 | stack - 0x158 | stack - 0xf0
  char v14 [16]; // q0 | stack - 0x158 | stack - 0xd0
  void *v15; // x0
  struct_12 *v16; // x0 | x22
  unsigned long v17; // ram 0x109875000 | x0
  void *v18; // x1
  unsigned long v19; // x22 | x8
  long v20; // x0 | x21 | x23 | x24
  long v21; // q1 | ram 0x109875010 | x21 | x23 | x24 | x28 | x8
  long v22; // x1 | x22 | x26
  long v23; // d1 | ram 0x109875008 | x23 | x27
  unsigned long v24; // x0 | x1 | x2 | x28 | x8 | x9
  char v25; // b0 | stack - 0x138
  char v26; // h0
  undefined15 v27; // q0
  char v28; // s0
  undefined14 v29; // q0
  char v30; // s0
  undefined13 v31; // q0
  char v32; // d0
  undefined12 v33; // q0
  char v34; // d0
  undefined11 v35; // q0
  char v36; // d0
  undefined10 v37; // q0
  char v38; // d0
  undefined9 v39; // q0
  unsigned long v40; // q0 | stack - 0x130
  unsigned long v41; // stack - 0x148 | x8
  char v42; // b0 | stack - 0x138 | w8
  undefined7 v43; // stack - 0x137
  long v44; // d0 | d1 | q0 | stack - 0x130 | stack - 0xa0
  unsigned long v45; // q0 | q1 | stack - 0x128 | stack - 0x98 | x8
  long v46; // d0 | stack - 0x120 | stack - 0x90 | x8
  long v47; // q0 | stack - 0x118 | stack - 0x88
  long v48; // d1 | stack - 0x110 | stack - 0x80 | x8
  char v49 [16]; // q0 | q1 | stack - 0x108 | x8
  unsigned long v50; // stack - 0x148 | stack - 0xe0 | x8
  unsigned long v51; // stack - 0x148 | stack - 0xc0 | x8
  unsigned long v52; // q0 | stack - 0x138 | stack - 0xa8
  long v53; // d1 | stack - 0xa0
  char v54 [16]; // d0 | q0 | q1 | ram 0x109879d10 | stack - 0x120 | stack - 0x128 | stack - 0x90 | stack - 0x98 | x8
  char v55 [16]; // q0 | q1 | ram 0x109879d20 | stack - 0x88 | x8
  
  if (__RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a1,a2) & 1)
    return;
  v19 = a2->field_0x0;
  if ((*a1 < 0) || ((long)v19 < 0)) {
    v24 = v19 ^ 0x8000000000000000;
    if (0 <= (long)v19)
      v24 = 5;
    if (3 <= (long)v24) { // branch-flip
      if (v24 != 3) { // branch-flip
        if (v24 != 4) { // branch-flip
          memcpy(&v54,&dat_109879d10,0x10);
          memcpy(&v55,&dat_109879d20,0x10);
          v11 = 0;
          v52 = 8;
          v53 = 0;
          __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(&v11,a2);
          v10 = v11;
          v43 = (undefined7)((unsigned long)v52 >> 8);
          v42 = (char)v52;
          v44 = v53;
          v45 = *(unsigned long *)v54;
          v46 = *(unsigned long *)&v54[8];
          v47 = *(unsigned long *)v55;
          v48 = *(unsigned long *)&v55[8];
          *(unsigned __int128 *)v49 = *(char (*)[16])&a2[1].field_0x18;
        }
        else {
          __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECse8sEpx4w0MC_14delta_settings((unsigned long)&v10 | 8,a2->field_0x10,a2->field_0x18);
          v10 = -0x7ffffffffffffffc;
        }
      }
      else {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone((unsigned long)&v10 | 8,a2->field_0x8);
        v10 = -0x7ffffffffffffffd;
      }
    }
    else if (v24) { // branch-flip
      if (v24 != 1) { // branch-flip
        v25 = a2->field_0x8[0];
        v26 = a2->field_0x8[1];
        v28 = a2->field_0x8[2];
        v30 = a2->field_0x8[3];
        v32 = a2->field_0x8[4];
        v34 = a2->field_0x8[5];
        v36 = a2->field_0x8[6];
        v38 = a2->field_0x8[7];
        v40 = a2->field_0x10;
        v39 = CONCAT81(v40,v38);
        v37 = CONCAT91(v39,v36);
        v35 = CONCAT101(v37,v34);
        v33 = CONCAT111(v35,v32);
        v31 = CONCAT121(v33,v30);
        v29 = CONCAT131(v31,v28);
        v27 = CONCAT141(v29,v26);
        v43 = (undefined7)v27;
        v10 = -0x7ffffffffffffffe;
        v42 = v25;
        v44 = v40;
      }
      else {
        v42 = a2->field_0x8[0];
        v10 = -0x7fffffffffffffff;
      }
    }
    else {
      v10 = -0x8000000000000000;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(a0);
    a0->field_0x20 = v46;
    a0->field_0x28 = v47;
    a0->field_0x30 = v48;
    a0->field_0x38 = *(unsigned long *)v49;
    a0->field_0x40 = *(unsigned long *)&v49[8];
    a0->field_0x0 = v10;
    a0->field_0x8 = CONCAT71(v43,v42);
    a0->field_0x10 = v44;
    *(unsigned long *)a0->field_0x18 = v45;
    return;
  }
  if (0 <= a0->field_0x0) { // branch-flip
    v20 = a1[1];
    v19 = a1[2];
    if (!v19) goto label_104a5d2b8;
label_104a5d144:
    v22 = v19 * 0x68;
    v24 = a2->field_0x10;
    if (!v24) {
      do {
        __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeBO_ECse8sEpx4w0MC_14delta_settings(&v10,a0,v20);
        if (v10 != -1)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&v10);
        v20 += 0x68;
        v22 -= 0x68;
      } while (v22);
      return;
    }
    v23 = *(long *)a2->field_0x8;
    if (v24 == 1) {
      v21 = v20;
      do {
        v24 = *(unsigned long *)(v21 + 0x10);
        if (((v24 != *(unsigned long *)(v23 + 0x10)) || (v18 = *(void **)(v23 + 8), v15 = *(void **)(v21 + 8), memcmp(v15,v18,v24))) && (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeBO_ECse8sEpx4w0MC_14delta_settings(&v10,a0,v21), v10 != -1))
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&v10);
        v21 += 0x68;
        v22 -= 0x68;
      } while (v22);
      v22 = v23 + 0x68;
      goto label_104a5d2d0;
    }
    v21 = v20;
    do {
      v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&a2[1].field_0x18,v21);
      if ((__RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofBL_ECse8sEpx4w0MC_14delta_settings(a2,v17,v21) != 1) && (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeBO_ECse8sEpx4w0MC_14delta_settings(&v10,a0,v21), v10 != -1))
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&v10);
      v21 += 0x68;
      v22 -= 0x68;
    } while (v22);
  }
  else {
    v16 = (struct_12 *)(*dat_1099fcff8)();
    if (v16->field_0x10 != '\x01') { // branch-flip
      *(unsigned __int128 *)v2 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v22 = SUB168(*(unsigned __int128 *)v2,8);
      v20 = SUB168(*(unsigned __int128 *)v2,0);
      v16->field_0x8 = v22;
      v16->field_0x10 = 1;
    }
    else {
      v20 = v16->field_0x0;
      v22 = v16->field_0x8;
    }
    v16->field_0x0 = v20 + 1;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(a0);
    a0->field_0x0 = 0;
    a0->field_0x8 = 8;
    a0->field_0x10 = 0;
    v21 = dat_109875010;
    v23 = dat_109875008;
    v3 = dat_109874ff9;
    v4 = dat_109874ffa;
    v5 = dat_109874ffb;
    v6 = dat_109874ffc;
    v7 = dat_109874ffd;
    v8 = dat_109874ffe;
    v9 = dat_109874fff;
    v17 = dat_109875000;
    a0->field_0x18[0] = dat_109874ff8;
    a0->field_0x18[1] = v3;
    a0->field_0x18[2] = v4;
    a0->field_0x18[3] = v5;
    a0->field_0x18[4] = v6;
    a0->field_0x18[5] = v7;
    a0->field_0x18[6] = v8;
    a0->field_0x18[7] = v9;
    a0->field_0x20 = v17;
    a0->field_0x28 = v23;
    a0->field_0x30 = v21;
    a0->field_0x38 = v20;
    a0->field_0x40 = v22;
    v20 = a1[1];
    v19 = a1[2];
    if (v19) goto label_104a5d144;
label_104a5d2b8:
    v23 = *(long *)a2->field_0x8;
    v24 = a2->field_0x10;
  }
  if (!v24)
    return;
  v22 = v23 + v24 * 0x68;
label_104a5d2d0:
  v23 += 0x18;
  while( true ) {
    if (v19) { // branch-flip
      if (v19 != 1) { // branch-flip
        *(unsigned __int128 *)v2 = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofBL_ECse8sEpx4w0MC_14delta_settings(a1,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&a1[7],v23 + -0x18),v23 + -0x18);
        v24 = SUB168(*(unsigned __int128 *)v2,8);
        if (!(SUB168(*(unsigned __int128 *)v2,0) & 1)) goto label_104a5d3b4;
        if (v19 <= v24)
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v19,0x109879708); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      else {
        v24 = *(unsigned long *)(v23 + -8);
        if ((v24 != *(unsigned long *)(v20 + 0x10)) || (v18 = *(void **)(v20 + 8), v15 = *(void **)(v23 + -0x10), memcmp(v15,v18,v24))) goto label_104a5d3b4;
        v24 = 0;
      }
      v1 = v20 + v24 * 0x68 + 0x18;
      v21 = 0x1086b3c20;
      if (v1)
        v21 = v1;
      v24 = __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v21,v23);
    }
    else {
label_104a5d3b4:
      v21 = 0x1086b3c20;
      v24 = __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(0x1086b3c20,v23);
    }
    if (!(v24 & 1)) {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,v23 + -0x18);
      memcpy(&v13,&v12,0x10);
      v50 = v41;
      v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&a0->field_0x38,v13);
      memcpy(&v14,&v12,0x10);
      v51 = v41;
      __RNvMNtNtCsdUSM20XaA0S_8indexmap5inner5entryINtNtNtB6_3map5entry5EntryNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3newCse8sEpx4w0MC_14delta_settings(&v10,a0,v17,v14);
      if (v10 != -1) { // branch-flip
        v2[8] = v42;
        *(unsigned long *)v2 = v10;
        memcpy(&v2[9],&v43,7);
        v52 = SUB168(*(unsigned __int128 *)v2,8);
        v11 = v10;
        *(long *)&v54[8] = v46;
      }
      else {
        v52 = CONCAT71(v43,v42);
        v11 = -1;
      }
      *(unsigned long *)v54 = v45;
      v10 = -0x8000000000000000;
      __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(__RNvMsd_NtCsiplOEWqr4uH_10serde_json3mapNtB5_5Entry9or_insert(&v11,&v10),v21,v23);
    }
    v21 = v23 + 0x50;
    v23 += 0x68;
    if (v21 == v22)
      return;
  }
}
