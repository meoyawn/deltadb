// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: local_turns::serialize_feedback_candidate
// Address: 0x1015d81ac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsaMBZRxWanwt_11local_turns28serialize_feedback_candidate(long *a0,struct_92 *a1,long a2,long *a3,long *a4,long *a5) // return-dupe
{
  long v1; // x1 | x21
  bool v2; // stack - 0xef | w8
  unsigned long v3; // stack - 0x1b0
  undefined8 v4; // stack - 0x108
  unsigned long *v5; // stack - 0x190 | stack - 0xe8 | x8
  long v6; // stack - 0xa0 | x1 | x2 | x24 | x8
  unsigned long v7; // stack - 0x198
  char v8 [16]; // d0 | q0 | stack - 0x148 | stack - 0x150 | stack - 0x198 | stack - 0x1a8 | stack - 0x1b0
  char v9 [8]; // q0 | q1 | ram 0x10774e700 | stack - 0xf0 | w8
  long v10; // q1 | stack - 0x160 | x0
  long *v11; // d0 | stack - 0x150 | stack - 0x98 | x0 | x8 | x9
  unsigned long *v12; // stack - 0x190 | x0
  unsigned long v13; // x0
  char (*v14)[16]; // x0
  long *v15; // stack - 0x98 | x0 | x20 | x8
  long v16; // x1
  long v17; // x1 | x21 | x9
  unsigned long v18; // x9
  long v19; // x20
  char (*v20)[16]; // x25
  unsigned __int128 v21; // x1:x0
  char (*v22)[16]; // stack - 0x1a8 | x0
  unsigned long v23; // stack - 0x1a0 | x8
  unsigned long *v24; // stack - 0x190 | x0
  unsigned long v25; // stack - 0x188 | x8
  unsigned long v26; // stack - 0x180
  unsigned long v27; // d0 | stack - 0x178
  char v28 [16]; // d1 | q0 | q1 | ram 0x1095a4c48 | stack - 0x170
  long v29; // stack - 0x158 | x1 | x8
  long v30; // d1 | stack - 0x140 | stack - 0x188 | stack - 0x1a0 | stack - 0x88 | stack - 0xf8 | x8
  unsigned long v31; // q1 | stack - 0x138 | stack - 0x80
  char v32 [16]; // q0 | stack - 0x130 | stack - 0x78
  char v33 [16]; // q1 | stack - 0x120 | stack - 0x68
  unsigned long v34; // stack - 0x110 | stack - 0x58 | x8
  unsigned long *v35; // stack - 0x100 | x0
  unsigned long v36; // stack - 0xf8 | x8
  char v37 [16]; // q0 | stack - 0x180 | stack - 0x188 | stack - 0xe0 | x8
  unsigned long v38; // d0 | stack - 0x178 | stack - 0xd0
  unsigned long v39; // q0 | stack - 0x170 | stack - 0xc8
  unsigned long v40; // d1 | stack - 0x168 | stack - 0xc0
  long v41; // q1 | stack - 0x160 | stack - 0xb8
  long v42; // stack - 0x158 | stack - 0xb0 | x8
  long v43; // q0 | stack - 0x148 | stack - 0x90 | x10 | x9
  long v44; // d1 | stack - 0x88 | x8
  unsigned long v45; // q1 | stack - 0x80
  char v46 [16]; // q0 | stack - 0x78
  char v47 [16]; // q1 | stack - 0x68
  unsigned long v48; // stack - 0x58 | x8
  
  if (a1->field_0x0 < 0) goto label_1015d85f0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v12 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1);
  if (v12) { // branch-flip
    *v12 = 0x736567617373656d;
    v7 = 8;
    v24 = v12;
    v25 = 8;
    if (a4 <= a3) { // branch-flip
      if (a3 < a5) goto label_1015d8634;
      v20 = (char (*)[16])&v4;
      v11 = (long *)(a2 + (long)a4 * 0x48);
      v43 = a2 + (long)a5 * 0x48;
      v44 = a2 + (long)a3 * 0x48;
      v6 = a2;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB23_6cloned6ClonedINtNtB23_5chain5ChainINtNtNtB27_5slice4iter4IterBU_EB3u_EENvYBU_INtNtB27_7convert4IntoBU_E4intoEE9from_iterCsaMBZRxWanwt_11local_turns(&v5,&v6);
      *(unsigned long *)v9 = 0x8000000000000004;
      v13 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&a1[1],&v7);
      *(unsigned long *)v8 = v7;
      *(unsigned long **)&v8[8] = (char (*)[16])v24;
      v30 = v25;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsaMBZRxWanwt_11local_turns(&v6,a1,v13,v8,v9);
      *(unsigned long *)&v8[8] = (char (*)[16])v43;
      *(unsigned long *)v8 = (unsigned long)v11;
      v30 = v44;
      v31 = v45;
      memcpy(&v32,&v46,0x10);
      memcpy(&v33,&v47,0x10);
      v34 = v48;
      if (v11 != (long *)0xffffffffffffffff)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsaMBZRxWanwt_11local_turns(v8);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
      if (!v14) goto label_1015d86a0;
      *v14 = dat_107d9c480;
      v3 = 0x10;
      v22 = v14;
      v23 = 0x10;
      a3 = (long *)(*dat_1099fcff8)();
      if (*(char *)&a3[2] != '\x01') goto label_1015d864c;
      v10 = *a3;
      v29 = a3[1];
    }
    else {
      __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,a4,a3,0x1095a6950);
label_1015d8634:
      __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(a5,a3,a3,0x1095a6938);
label_1015d864c:
      v21 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v29 = SUB168(v21,8);
      v10 = SUB168(v21,0);
      a3[1] = v29;
      *(char *)&a3[2] = 1;
    }
    *a3 = v10 + 1;
    v7 = 0;
    v24 = (unsigned long *)0x8;
    v25 = 0;
    v27 = SUB168(dat_1095a4c38,8);
    v26 = SUB168(dat_1095a4c38,0);
    memcpy(&v28,&dat_1095a4c48,0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1);
    if (v12) {
      *v12 = dat_107d9eadc;
      v12[1] = CONCAT35(dat_107d9eae9,dat_107d9eae4);
      *(unsigned long *)((long)v12 + 0xd) = CONCAT53(dat_107d9eaec,dat_107d9eae9);
      v4 = 0x15;
      v35 = v12;
      v36 = 0x15;
      memcpy(&v9,&dat_10774e700,0x10);
      *(unsigned long *)v37 = (long)a5 - (long)a4;
      v13 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&v10,&v4);
      *(unsigned __int128 *)v8 = *v20;
      v30 = v36;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsaMBZRxWanwt_11local_turns(&v6,&v7,v13,v8,v9);
      *(unsigned __int128 *)v8 = v20[7];
      v30 = *(long *)v20[8];
      v31 = ((unsigned long *)v20[8])[1];
      *(unsigned __int128 *)v32 = v20[9];
      *(unsigned __int128 *)v33 = v20[10];
      v34 = v48;
      if (*(long *)v20[7] != -1)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsaMBZRxWanwt_11local_turns(v8);
      v38 = v27;
      v39 = *(unsigned long *)v28;
      v40 = *(unsigned long *)&v28[8];
      v41 = v10;
      v42 = v29;
      *(unsigned long *)&v37[8] = v26;
      *(unsigned long *)v37 = v25;
      v5 = v24;
      *(unsigned long *)v9 = (char[8])v7;
      v13 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&a1[1],&v3);
      *(unsigned long *)v8 = v3;
      *(char (**)[16])&v8[8] = v22;
      v30 = v23;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsaMBZRxWanwt_11local_turns(&v6,a1,v13,v8,v9);
      *(unsigned __int128 *)v8 = v20[7];
      v30 = *(long *)v20[8];
      v31 = ((unsigned long *)v20[8])[1];
      *(unsigned __int128 *)v32 = v20[9];
      *(unsigned __int128 *)v33 = v20[10];
      v34 = v48;
      if (*(long *)v20[7] != -1)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsaMBZRxWanwt_11local_turns(v8);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
      if (v15) {
        v6 = 0x80;
        v11 = v15;
        *(unsigned long *)v8 = (unsigned long)&v6;
        v17 = a1->field_0x30;
        *(char *)v15 = 0x7b;
        v43 = 1;
        v2 = v17 != 0;
        if (!v2) {
          ((char *)v15)[1] = 0x7d;
          v43 = 2;
        }
        *(unsigned long *)v9 = (char[8])(CONCAT71(SUB167(*(unsigned __int128 *)v9,2),v2) << 8);
        v5 = (unsigned long *)v8;
        v19 = a1->field_0x10 * 0x68;
        v17 = a1->field_0x8;
        do {
          if (!v19) {
            if (v9[0] & 1) { // branch-flip
              __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("internal error: entered unreachable code",0x28,0x1095a7090);
              v15 = NULL;
              v17 = v16;
label_1015d8678:
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsaMBZRxWanwt_11local_turns(v15,v17,1,1,1);
              v17 = v15[2];
label_1015d8548:
              *(char *)(v15[1] + v17) = 0x7d;
              v15[2] = v17 + 1;
            }
            else if (v9[1]) {
              v15 = (long *)*v5;
              v17 = v15[2];
              if (*v15 == v17) goto label_1015d8678;
              goto label_1015d8548;
            }
            v15 = v11;
            if (v6 != -1) {
              *a0 = v6;
              a0[1] = (long)v11;
              a0[2] = v43;
              return;
            }
            goto label_1015d8578;
          }
          v1 = v17 + 0x68;
          v15 = (long *)__RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryNtNtBR_6string6StringNtNtB8_5value5ValueECsaMBZRxWanwt_11local_turns(v9,v17,v17 + 0x18);
          v19 -= 0x68;
          v17 = v1;
        } while (!v15);
        if (v6)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v6,1);
label_1015d8578:
        if (*v15 != 1) { // branch-flip
          if ((!*v15) && (v15[2]))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[1],v15[2],1);
        }
        else {
          v18 = v15[1] & 3;
          if (2 <= v18 - 2 && v18) {
            v11 = (long *)(v15[1] - 1);
            v6 = CONCAT71(SUB87(v6,1),3);
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v11);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,0x28,8);
label_1015d85f0:
        *(char *)&a0[1] = 1;
        *a0 = -1;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
label_1015d86a0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
}
