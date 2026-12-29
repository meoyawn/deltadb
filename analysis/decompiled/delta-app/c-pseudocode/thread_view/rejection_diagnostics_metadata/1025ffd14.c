// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::rejection_diagnostics_metadata
// Address: 0x1025ffd14; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8IpwkmZUuEM_11thread_view30rejection_diagnostics_metadata(unsigned long *a0,void *a1)
{
  long v1; // x21 | x25
  char v2 [16]; // stack - 0x120
  undefined8 v3; // stack - 0xc8 | x21 | x28
  undefined8 v4; // stack - 0x208 | stack - 0xb8 | x8 | x9
  long v5; // q1 | stack - 0x1a0 | x0
  unsigned long v6; // stack - 0x148
  char v7 [16]; // d0 | q0 | stack - 0x130 | stack - 0x190 | stack - 0x1f0 | stack - 0xc8 | stack - 0xd0 | x0 | x19 | x21 | x28 | x8 | x9
  unsigned long v8; // d1 | stack - 0x1d8
  char v9 [16]; // d0 | q0 | q1 | stack - 0x140 | stack - 0x148 | stack - 0x188 | stack - 0x190 | stack - 0xc8 | x19 | x8
  char v10 [16]; // q0 | q1 | ram 0x10774e700 | stack - 0x118 | stack - 0x128 | stack - 0x130 | stack - 0x190 | stack - 0x1f0 | stack - 0xd0 | w8 | x21 | x8
  char v11 [16]; // q0 | q1 | stack - 0x118 | stack - 0x120 | stack - 0x128 | stack - 0x178 | stack - 0xc0 | x0 | x21 | x22
  unsigned long v12; // q1 | stack - 0x158 | stack - 0x98 | stack - 0xf8
  struct_12 *v13; // x0 | x21
  char (*v14)[16]; // stack - 0x140 | x0
  long v15; // stack - 0xc8 | stack - 0xd0 | x0 | x19
  char *v16; // x0
  long v17; // stack - 0xc8 | x21 | x25 | x28 | x8
  long v18; // x19
  unsigned long v19; // stack - 0x118 | stack - 0x128 | stack - 0xd8 | stack - 0xe8 | x19 | x21 | x23
  unsigned long v20; // x0 | x22
  long v21; // stack - 0x1f8 | stack - 0xb0 | x1 | x22 | x8 | x9
  void *v22; // stack - 0xe0 | x0 | x23 | x24
  undefined8 v23; // stack - 0x1f0 | stack - 0xd0 | x0 | x24 | x9
  void *v24; // x25
  long v25; // stack - 0x120 | stack - 0xc0 | x27 | x8
  char v26 [16]; // q0 | ram 0x10774e700 | stack - 0x1f0 | x1:x0
  unsigned long v27; // q1 | stack - 0x1d0
  unsigned long v28; // d0 | stack - 0x1c8
  char v29 [16]; // d0 | q0 | ram 0x1096305f8 | stack - 0x1c0
  char v30 [16]; // d1 | q0 | q1 | ram 0x109630608 | stack - 0x1b0
  long v31; // stack - 0x198 | x1 | x8
  unsigned long v32; // d1 | stack - 0x138 | stack - 0x180 | stack - 0xb8 | x8
  long v33; // q1 | stack - 0x178 | stack - 0xb0
  char v34 [16]; // d0 | q0 | stack - 0x170 | stack - 0xa0 | stack - 0xa8
  char v35 [16]; // d1 | q1 | stack - 0x160 | stack - 0x90 | stack - 0x98
  unsigned long v36; // stack - 0x150 | stack - 0x88 | x8
  char (*v37)[16]; // stack - 0x140 | x0
  unsigned long v38; // stack - 0x138 | x8
  long v39; // d0 | stack - 0x110 | stack - 0x170 | stack - 0xb0
  unsigned long v40; // q0 | stack - 0x108 | stack - 0x168 | stack - 0xa8
  unsigned long v41; // d1 | stack - 0x100 | stack - 0x160 | stack - 0xa0
  unsigned long v42; // d0 | stack - 0x150 | stack - 0x90 | stack - 0xf0 | x8
  unsigned long v43; // q0 | stack - 0x88 | stack - 0xd8 | stack - 0xe8 | x1 | x23
  void *v44; // d1 | stack - 0x80 | stack - 0xe0 | x0 | x24
  unsigned long v45; // q1 | stack - 0x78 | stack - 0xd8 | stack - 0xe8 | x23
  char v46 [16]; // d1 | q0 | q1 | stack - 0x120 | stack - 0x188 | stack - 0x208 | stack - 0xc0 | x27 | x8 | x9
  long v47; // d0 | q1 | stack - 0x110 | stack - 0x1f8 | stack - 0xb0 | x8 | x9
  unsigned long v48; // q0 | stack - 0x108 | stack - 0xa8
  unsigned long v49; // d1 | stack - 0x100 | stack - 0xa0
  unsigned long v50; // q1 | stack - 0x98 | stack - 0xf8
  unsigned long v51; // d0 | stack - 0x90 | stack - 0xf0
  unsigned long v52; // q0 | stack - 0x88 | stack - 0xe8 | x1 | x8
  void *v53; // d1 | stack - 0x80 | stack - 0xe0
  unsigned long v54; // q1 | stack - 0x78 | stack - 0xd8
  
  v13 = (struct_12 *)(*dat_1099fcff8)();
  if (v13->field_0x10 != '\x01') { // branch-flip
    v26 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v31 = SUB168(v26,8);
    v5 = SUB168(v26,0);
    v13->field_0x8 = v31;
    v13->field_0x10 = 1;
  }
  else {
    v5 = v13->field_0x0;
    v31 = v13->field_0x8;
  }
  v13->field_0x0 = v5 + 1;
  v8 = 0;
  v27 = 8;
  v28 = 0;
  memcpy(&v29,&dat_1096305f8,0x10);
  memcpy(&v30,&dat_109630608,0x10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1);
  if (v14) { // branch-flip
    *(unsigned short *)&(*v14)[4] = 0x6e6f;
    *(unsigned int *)*v14 = 0x73616572;
    v6 = 6;
    v37 = v14;
    v38 = 6;
    v19 = ((unsigned long *)a1)[2];
    if (0 <= (long)v19) goto label_1025ffdd4;
    v23 = 0;
    do {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v23,v19);
label_1025ffdd4:
      if (!v19) {
        *(void **)v11 = (void *)0x1;
        goto label_1025ffe0c;
      }
      v22 = ((void **)a1)[1];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v23 = 1;
      *(void **)v11 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1);
    } while (!*(void **)v11);
    memcpy(*(void **)v11,v22,v19);
label_1025ffe0c:
    *(unsigned long *)&v10[8] = v19;
    *(unsigned long *)v10 = 0x8000000000000003;
    *(unsigned long *)&v11[8] = v19;
    v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
    *(unsigned long *)v9 = v6;
    *(char (**)[16])&v9[8] = v37;
    v32 = v38;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v23,v9,v10);
    *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
    *(unsigned long *)v9 = *(unsigned long *)&v7[8];
    v32 = *(unsigned long *)&v46[8];
    v33 = v47;
    *(unsigned long *)&v34[8] = v49;
    *(unsigned long *)v34 = v48;
    *(unsigned long *)&v35[8] = v51;
    *(unsigned long *)v35 = v50;
    v36 = v52;
    if (*(unsigned long *)&v7[8] != -1)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
    if (!v14) goto label_1026007f4;
    *v14 = dat_107790190;
    v6 = 0x10;
    v37 = v14;
    v38 = 0x10;
    __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1q_EE9from_iterINtNtNtB2e_8adapters3map3MapINtNtNtB2g_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history29HistoryRejectedPayloadVariantENCNvCs8IpwkmZUuEM_11thread_view30rejection_diagnostics_metadatas_0EEB5s_(v7,((long *)a1)[4],((long *)a1)[4] + ((long *)a1)[5] * 0x20);
    v21 = v47;
    v23 = *(unsigned long *)v7;
    v3 = *(unsigned long *)&v7[8];
    v25 = *(unsigned long *)v46;
    v4 = *(unsigned long *)&v46[8];
    __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB4_10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer13serialize_map(v7,1,v49);
    if (*(unsigned long *)v7 != -2) {
      v39 = v47;
      v40 = v48;
      v41 = v49;
      v12 = v50;
      v42 = v51;
      v43 = v52;
      v44 = v53;
      v45 = v54;
      v18 = v25 * 0x68;
      v20 = 1;
      memcpy(&v10,&v7,0x10);
      memcpy(&v11,&v46,0x10);
      v17 = v3;
      do {
        if (!v18) {
label_1025ffff8:
          v47 = v39;
          v48 = v40;
          v49 = v41;
          v50 = v12;
          v51 = v42;
          v52 = v43;
          v53 = v44;
          v54 = v45;
          memcpy(&v7,&v10,0x10);
          memcpy(&v46,&v11,0x10);
          __RNvXs4_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB5_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap3end(v9,v7);
          if (*(unsigned long *)v9 != -1) {
            v39 = *(unsigned long *)v34;
            v40 = *(unsigned long *)&v34[8];
            v41 = *(unsigned long *)v35;
            v12 = *(unsigned long *)&v35[8];
            v42 = v36;
            *(unsigned long *)&v11[8] = v33;
            *(unsigned long *)v11 = (void *)v32;
            memcpy(&v10,&v9,0x10);
            v20 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
            *(unsigned long *)v9 = v6;
            *(char (**)[16])&v9[8] = v37;
            v32 = v38;
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v20,v9,v10);
            *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
            *(unsigned long *)v9 = *(unsigned long *)&v7[8];
            v32 = *(unsigned long *)&v46[8];
            v33 = v47;
            *(unsigned long *)&v34[8] = v49;
            *(unsigned long *)v34 = v48;
            *(unsigned long *)&v35[8] = v51;
            *(unsigned long *)v35 = v50;
            v36 = v52;
            if (*(unsigned long *)&v7[8] != -1)
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
            if (v21) {
              v17 = v21 * 8 + 8;
              v21 = v21 + v17 + 9;
              if (v21)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4 - v17,v21,8);
            }
            if (v25) {
              v21 = v3 + 0x18;
              do {
                if (*(long *)(v21 + -0x18))
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v21 + -0x10),*(long *)(v21 + -0x18),1);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v21);
                v21 += 0x68;
                v25 -= 1;
              } while (v25);
            }
            if (v23)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v23 * 0x68,8);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd,1);
            v26 = dat_10774e700;
            if (v14) {
              *(unsigned long *)*v14 = CONCAT35(s_107e34e79._5_3_,s_107e34e79._0_5_);
              *(unsigned long *)&(*v14)[5] = CONCAT53(s_107e34e79._8_5_,s_107e34e79._5_3_);
              v6 = 0xd;
              v37 = v14;
              v38 = 0xd;
              memcpy(&v10,&dat_10774e700,0x10);
              *(unsigned long *)v11 = (void *)((unsigned long *)a1)[6];
              v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
              *(unsigned long *)v9 = v6;
              *(char (**)[16])&v9[8] = v37;
              v32 = v38;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v23,v9,v10);
              *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
              *(unsigned long *)v9 = *(unsigned long *)&v7[8];
              v32 = *(unsigned long *)&v46[8];
              v33 = v47;
              *(unsigned long *)&v34[8] = v49;
              *(unsigned long *)v34 = v48;
              *(unsigned long *)&v35[8] = v51;
              *(unsigned long *)v35 = v50;
              v36 = v52;
              if (*(unsigned long *)&v7[8] != -1)
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1);
              if (!v14) goto label_1026008ac;
              *(unsigned long *)*v14 = *(unsigned long *)&s_107e34e79[0xd];
              *(unsigned long *)&(*v14)[8] = CONCAT17(s_107e34e79[0x1c],s_107e34e79._21_7_);
              *(unsigned long *)&(*v14)[0xf] = CONCAT71(s_107e34e79._29_7_,s_107e34e79[0x1c]);
              v6 = 0x17;
              v37 = v14;
              v38 = 0x17;
              v19 = ((unsigned long *)a1)[8];
              v25 = 0;
              if (v19 <= ((unsigned long *)a1)[9])
                v25 = ((unsigned long *)a1)[9] - v19;
              memcpy(&v10,&v26,0x10);
              *(unsigned long *)v11 = (void *)v25;
              v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
              *(unsigned long *)v9 = v6;
              *(char (**)[16])&v9[8] = v37;
              v32 = v38;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v23,v9,v10);
              *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
              *(unsigned long *)v9 = *(unsigned long *)&v7[8];
              v32 = *(unsigned long *)&v46[8];
              v33 = v47;
              *(unsigned long *)&v34[8] = v49;
              *(unsigned long *)v34 = v48;
              *(unsigned long *)&v35[8] = v51;
              *(unsigned long *)v35 = v50;
              v36 = v52;
              if (*(unsigned long *)&v7[8] != -1)
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1);
              if (!v14) goto label_1026008b8;
              *(unsigned long *)*v14 = *(unsigned long *)&s_107e34e79[0x24];
              *(unsigned long *)&(*v14)[8] = CONCAT35(s_107e34e79._49_3_,s_107e34e79._44_5_);
              *(unsigned long *)&(*v14)[0xd] = CONCAT53(s_107e34e79._52_5_,s_107e34e79._49_3_);
              v6 = 0x15;
              v37 = v14;
              v38 = 0x15;
              v25 = 0;
              if (v19 <= ((unsigned long *)a1)[10])
                v25 = ((unsigned long *)a1)[10] - v19;
              memcpy(&v10,&v26,0x10);
              *(unsigned long *)v11 = (void *)v25;
              v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
              *(unsigned long *)v9 = v6;
              *(char (**)[16])&v9[8] = v37;
              v32 = v38;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v23,v9,v10);
              *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
              *(unsigned long *)v9 = *(unsigned long *)&v7[8];
              v32 = *(unsigned long *)&v46[8];
              v33 = v47;
              *(unsigned long *)&v34[8] = v49;
              *(unsigned long *)v34 = v48;
              *(unsigned long *)&v35[8] = v51;
              *(unsigned long *)v35 = v50;
              v36 = v52;
              if (*(unsigned long *)&v7[8] != -1)
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,1);
              if (!v14) {
label_102600894:
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x18);
                goto label_1026008a0;
              }
              *v14 = *(unsigned __int128 *)&s_107e34e79[0x39];
              *(unsigned long *)v14[1] = *(unsigned long *)&s_107e34e79[0x49];
              v6 = 0x18;
              v37 = v14;
              v38 = 0x18;
              v10[8] = ((char *)a1)[0x68];
              *(unsigned long *)v10 = 0x8000000000000001;
              memset(&v10[9],0,7);
              v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
              *(unsigned long *)v9 = v6;
              *(char (**)[16])&v9[8] = v37;
              v32 = v38;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v23,v9,v10);
              *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
              *(unsigned long *)v9 = *(unsigned long *)&v7[8];
              v32 = *(unsigned long *)&v46[8];
              v33 = v47;
              *(unsigned long *)&v34[8] = v49;
              *(unsigned long *)v34 = v48;
              *(unsigned long *)&v35[8] = v51;
              *(unsigned long *)v35 = v50;
              v36 = v52;
              if (*(unsigned long *)&v7[8] != -1)
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
              if (v14) {
                *v14 = dat_1077901a0;
                v6 = 0x10;
                v37 = v14;
                v38 = 0x10;
                v10[8] = ((char *)a1)[0x69];
                *(unsigned long *)v10 = 0x8000000000000001;
                memset(&v10[9],0,7);
                v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
                *(unsigned long *)v9 = v6;
                *(char (**)[16])&v9[8] = v37;
                v32 = v38;
                __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v23,v9,v10);
                *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
                *(unsigned long *)v9 = *(unsigned long *)&v7[8];
                v32 = *(unsigned long *)&v46[8];
                v33 = v47;
                *(unsigned long *)&v34[8] = v49;
                *(unsigned long *)v34 = v48;
                *(unsigned long *)&v35[8] = v51;
                *(unsigned long *)v35 = v50;
                v36 = v52;
                if (*(unsigned long *)&v7[8] != -1)
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,1);
                memcpy(&v2,&v11,0x10);
                if (v14) {
                  *(unsigned long *)*v14 = *(unsigned long *)&s_107e34e79[0x51];
                  *(unsigned long *)&(*v14)[8] = *(unsigned long *)&s_107e34e79[0x59];
                  *(unsigned long *)v14[1] = *(unsigned long *)&s_107e34e79[0x61];
                  v6 = 0x18;
                  v37 = v14;
                  v38 = 0x18;
                  *(unsigned int *)&v11[4] = 0;
                  *(unsigned int *)v11 = ((unsigned int *)a1)[0x16];
                  memcpy(&v10,&v26,0x10);
                  *(unsigned long *)&v11[8] = SUB168(v2,8);
                  v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
                  *(unsigned long *)v9 = v6;
                  *(char (**)[16])&v9[8] = v37;
                  v32 = v38;
                  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v23,v9,v10);
                  *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
                  *(unsigned long *)v9 = *(unsigned long *)&v7[8];
                  v32 = *(unsigned long *)&v46[8];
                  v33 = v47;
                  *(unsigned long *)&v34[8] = v49;
                  *(unsigned long *)v34 = v48;
                  *(unsigned long *)&v35[8] = v51;
                  *(unsigned long *)v35 = v50;
                  v36 = v52;
                  if (*(unsigned long *)&v7[8] != -1)
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1);
                  memcpy(&v2,&v11,0x10);
                  if (v14) {
                    *(unsigned int *)v14[1] = 0x64657565;
                    *(unsigned long *)*v14 = *(unsigned long *)&s_107e34e79[0x69];
                    *(unsigned long *)&(*v14)[8] = *(unsigned long *)&s_107e34e79[0x71];
                    v6 = 0x14;
                    v37 = v14;
                    v38 = 0x14;
                    *(unsigned int *)&v11[4] = 0;
                    *(unsigned int *)v11 = ((unsigned int *)a1)[0x17];
                    memcpy(&v10,&v26,0x10);
                    *(unsigned long *)&v11[8] = SUB168(v2,8);
                    v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
                    *(unsigned long *)v9 = v6;
                    *(char (**)[16])&v9[8] = v37;
                    v32 = v38;
                    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v23,v9,v10);
                    *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
                    *(unsigned long *)v9 = *(unsigned long *)&v7[8];
                    v32 = *(unsigned long *)&v46[8];
                    v33 = v47;
                    *(unsigned long *)&v34[8] = v49;
                    *(unsigned long *)v34 = v48;
                    *(unsigned long *)&v35[8] = v51;
                    *(unsigned long *)v35 = v50;
                    v36 = v52;
                    if (*(unsigned long *)&v7[8] != -1)
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1);
                    memcpy(&v2,&v11,0x10);
                    if (v14) {
                      *(unsigned int *)v14[1] = 0x68737570;
                      *(unsigned long *)*v14 = *(unsigned long *)&s_107e34e79[0x7d];
                      *(unsigned long *)&(*v14)[8] = *(unsigned long *)&s_107e34e79[0x85];
                      v6 = 0x14;
                      v37 = v14;
                      v38 = 0x14;
                      *(unsigned int *)&v11[4] = 0;
                      *(unsigned int *)v11 = ((unsigned int *)a1)[0x18];
                      memcpy(&v10,&v26,0x10);
                      *(unsigned long *)&v11[8] = SUB168(v2,8);
                      v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
                      *(unsigned long *)v9 = v6;
                      *(char (**)[16])&v9[8] = v37;
                      v32 = v38;
                      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v23,v9,v10);
                      *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
                      *(unsigned long *)v9 = *(unsigned long *)&v7[8];
                      v32 = *(unsigned long *)&v46[8];
                      v33 = v47;
                      *(unsigned long *)&v34[8] = v49;
                      *(unsigned long *)v34 = v48;
                      *(unsigned long *)&v35[8] = v51;
                      *(unsigned long *)v35 = v50;
                      v36 = v52;
                      if (*(unsigned long *)&v7[8] != -1)
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v16 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x14,1);
                      memcpy(&v2,&v11,0x10);
                      if (v16) {
                        v16[0x10] = 'o';
                        v16[0x11] = 'u';
                        v16[0x12] = 'n';
                        v16[0x13] = 't';
                        *(unsigned long *)v16 = *(unsigned long *)&s_107e34e79[0x91];
                        *(unsigned long *)&v16[8] = *(unsigned long *)&s_107e34e79[0x99];
                        v6 = 0x14;
                        v37 = (char (*)[16])v16;
                        v38 = 0x14;
                        *(unsigned int *)&v11[4] = 0;
                        *(unsigned int *)v11 = ((unsigned int *)a1)[0x19];
                        memcpy(&v10,&v26,0x10);
                        *(unsigned long *)&v11[8] = SUB168(v2,8);
                        v23 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs8IpwkmZUuEM_11thread_view(&v5,&v6);
                        *(unsigned long *)v9 = v6;
                        *(char **)&v9[8] = v37;
                        v32 = v38;
                        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs8IpwkmZUuEM_11thread_view(v7,&v8,v23,v9,v10);
                        *(unsigned long *)&v9[8] = (char (*)[16])*(unsigned long *)v46;
                        *(unsigned long *)v9 = *(unsigned long *)&v7[8];
                        v32 = *(unsigned long *)&v46[8];
                        v33 = v47;
                        *(unsigned long *)&v34[8] = v49;
                        *(unsigned long *)v34 = v48;
                        *(unsigned long *)&v35[8] = v51;
                        *(unsigned long *)v35 = v50;
                        v36 = v52;
                        if (*(unsigned long *)&v7[8] != -1)
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view(v9);
                        a0[4] = *(unsigned long *)&v29[8];
                        a0[5] = *(unsigned long *)v30;
                        a0[6] = *(unsigned long *)&v30[8];
                        a0[7] = v5;
                        a0[8] = v31;
                        *a0 = v8;
                        a0[1] = v27;
                        a0[2] = v28;
                        a0[3] = *(unsigned long *)v29;
                        return;
                      }
                    }
                  }
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x14);
                }
                goto label_102600894;
              }
              goto label_1026007f4;
            }
label_1026008a0:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xd);
label_1026008ac:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
label_1026008b8:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
          }
          v15 = (long)*(unsigned long *)&v9[8];
          goto label_102600804;
        }
        if (*(unsigned long *)v10 == -1) {
          __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("internal error: entered unreachable codeserialize_value called before serialize_key",0x28,0x109650f88);
          goto label_1026007e8;
        }
        v19 = *(unsigned long *)(v17 + 0x10);
        if ((long)v19 < 0) {
          v20 = 0;
label_1025fffec:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v20,v19);
          goto label_1025ffff8;
        }
        if (v19) { // branch-flip
          v24 = *(void **)(v17 + 8);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v22 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1);
          if (!v22) goto label_1025fffec;
          memcpy(v22,v24,v19);
        }
        else {
          v22 = (void *)0x1;
        }
        if (v43 != 0xffffffffffffffff) {
          if (v43)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v43,1);
        }
        v1 = v17 + 0x68;
        v43 = v19;
        v44 = v22;
        v45 = v19;
        v15 = __RINvXs4_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_valueNtB8_5ValueECs8IpwkmZUuEM_11thread_view(v10,v17 + 0x18);
        v18 -= 0x68;
        v17 = v1;
      } while (!v15);
      if (*(unsigned long *)v10 != -1) goto label_10260082c;
      if (*(unsigned long *)&v10[8] != -1)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs8IpwkmZUuEM_11thread_view((unsigned long)v10 | 8);
      goto label_102600804;
    }
  }
  else {
label_1026007e8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
label_1026007f4:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
  }
  v15 = *(unsigned long *)&v7[8];
label_102600804:
  while( true ) {
    *(unsigned long *)v7 = v15;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valuethread_view::thread_connectivity::ThreadConnectivityDetails",0x2b,v7,0x1096369b8,0x109636758);
label_10260082c:
    __RINvMsa_NtCsftEwoegLXVZ_9hashbrown3rawNtB6_13RawTableInner16drop_inner_tablejNtNtNtNtCs1ndTrUC6f4R_14allocator_api26stable5alloc6global6GlobalECs8IpwkmZUuEM_11thread_view(&v11[8],&v12,8,8);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtNtB7_6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v10);
    if (*(unsigned long *)v10)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v10[8],*(unsigned long *)v10 * 0x68,8);
    if ((v43 != 0xffffffffffffffff) && (v43))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v43,1);
  }
}
