// Generated c pseudocode; not original source.
// Address: 0x10628db9c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag15insert_globally(char (*a0)[16],void *a1,long *a2,long *a3) // return-dupe
{
  bool v1; // tmp
  char v2 [16]; // q0 | stack - 0x178
  char v3 [16]; // q0 | stack - 0x11c | stack - 0x120 | stack - 0x1a0 | x9
  char v4 [16]; // q0 | stack - 0x11c | stack - 0x120 | stack - 0x160 | x9
  char v5 [16]; // q1 | stack - 0x190 | x8
  char v6 [16]; // q1 | stack - 0x150 | x9
  char v7 [16]; // q0 | stack - 0x88 | stack - 0xc0 | x1:x0
  int v8; // stack - 0x120
  unsigned int v9; // stack - 0x11c
  int *v10; // q1 | stack - 0x118 | stack - 0x1a8
  char v11 [17]; // stack - 0x71
  int v12; // stack - 0x120 | w8
  int v13; // stack - 0x120 | stack - 0xc0 | w8
  long v14; // stack - 0x178 | x8
  long v15; // stack - 0x138 | x8
  char v16 [16]; // q0 | q1 | stack - 0xd0
  char v17 [16]; // q1 | stack - 0x100
  long v18; // stack - 0x168 | stack - 0xc0 | x0 | x1 | x21 | x23 | x26 | x8
  unsigned long *v19; // stack - 0x110 | x0 | x27 | x28
  unsigned long v20; // d1 | x0
  char *v21; // stack - 0x108 | x1 | x10
  char *v22; // stack - 0x108 | stack - 0xc0 | x8
  char (*v23)[16]; // x8
  char (*v24)[16]; // x8
  char (*v25)[16]; // x0 | x9
  char (*v26)[16]; // x9
  int *v27; // stack - 0x118 | stack - 0xb0 | stack - 0xc0 | x0 | x10 | x24 | x25 | x26
  long v28; // x20
  long v29; // x22 | x24
  unsigned long *v30; // stack - 0x110 | stack - 0x130 | stack - 0x170 | stack - 0xb0 | x1 | x22 | x23
  unsigned long *v31; // stack - 0x110 | x22
  unsigned long *v32; // x22
  long v33; // x23
  unsigned long v34; // x23
  int *v35; // stack - 0x118 | stack - 0xb0 | stack - 0xc0 | x0 | x10 | x24 | x25 | x26
  int *v36; // stack - 0x118 | x0 | x25 | x26
  long *v37; // x25
  long v38; // x26
  unsigned long *v39; // stack - 0x110 | x0 | x27 | x28
  unsigned long v40; // q1
  unsigned long *v41; // stack - 0x170 | x0 | x20 | x22
  long v42; // stack - 0x168 | x21 | x8
  unsigned long *v43; // stack - 0x130 | x23
  unsigned long v44; // stack - 0x128 | x24 | x3
  unsigned int v45; // stack - 0x11c | w9
  int *v46; // q1 | stack - 0x118 | stack - 0x1a8 | x0 | x24 | x25 | x26 | x8
  unsigned long *v47; // stack - 0x110 | x0 | x1
  char *v48; // stack - 0x108 | x1 | x10
  char v49 [16]; // q2 | stack - 0xf0
  unsigned long v50; // stack - 0xe0 | x11
  unsigned int v51; // stack - 0x11c | stack - 0xbc | w9
  char (*v52)[16]; // q0 | stack - 0xb8 | x0 | x9
  int *v53; // stack - 0xb0 | stack - 0xc0 | x10 | x24 | x8
  char *v54; // stack - 0x108 | stack - 0xa8 | x1 | x10 | x9
  char v55 [16]; // q1 | stack - 0x100 | stack - 0xa0
  char v56 [16]; // q2 | stack - 0x90 | stack - 0xf0
  unsigned long v57; // stack - 0x80 | stack - 0xe0 | x11
  
  v35 = (int *)a3[1];
  v34 = a3[2];
  v18 = __RINvNtCs3D23YHuNlAj_7deltadb7history30validate_history_delta_batchesINtNtNtCs8Mbv00yxnRz_4core5slice4iter4IterNtB2_17HistoryDeltaBatchEEB4_(v35,&v35[v34 * 0x18]);
  if (v18) {
    *(unsigned long *)*a0 = 0xffffffffffffffff;
    *(long *)&(*a0)[8] = v18;
    goto label_10628dbec;
  }
  v22 = v11;
  v51 = (unsigned int)((unsigned long)v22 >> 0x20);
  v13 = (int)v22;
  if (2 <= v34) {
    if (0x15 <= v34) goto label_10628e178;
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchNCINvMB8_SB1m_20sort_unstable_by_keyNtB1o_12DeltaBatchIdNCNvMsD_B1o_NtB1o_13StoredHistory13update_remote0E0EB1q_(v35,v34,1,&v13);
    v22 = (char *)CONCAT44(v51,v13);
  }
label_10628dcbc:
  v51 = (unsigned int)((unsigned long)v22 >> 0x20);
  v13 = (int)v22;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchE8dedup_byNCINvB2_12dedup_by_keyNCNvMsD_BH_NtBH_13StoredHistory13update_remotes_0NtBH_12DeltaBatchIdE0EBJ_(a3,v11);
  v35 = (int *)a3[2];
  if (v35) { // branch-flip
    v36 = (int *)a3[1];
    v34 = (long)v35 << 5;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v52 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v34,8);
    if (!v52) goto label_10628e16c;
    v23 = (char (*)[16])&v36[6];
    v25 = v52;
    v27 = v35;
    do {
      v24 = &v23[6];
      v20 = *(unsigned long *)v23[1];
      v40 = ((unsigned long *)v23[1])[1];
      v26 = &v25[2];
      *v25 = *v23;
      *(unsigned long *)v25[1] = v20;
      *(unsigned long *)&v25[1][8] = v40;
      v27 = (int *)((long)v27 + -1);
      v23 = v24;
      v25 = v26;
    } while (v27);
  }
  else {
    v52 = (char (*)[16])0x8;
  }
  v51 = (unsigned int)((unsigned long)v35 >> 0x20);
  v13 = (int)v35;
  v53 = v35;
  __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag10new_deltas(&v12,a1,&v13);
  v30 = v47;
  v27 = v46;
  v18 = CONCAT44(v45,v12);
  v46 = SUB168(dat_109948800,8);
  v10 = v46;
  v45 = SUB164(dat_109948800,4);
  v9 = v45;
  v12 = SUB164(dat_109948800,0);
  v8 = v12;
  v48 = SUB168(dat_109948810,8);
  v22 = v48;
  v47 = SUB168(dat_109948810,0);
  v31 = v47;
  if (v30) {
    v29 = (long)v30 << 5;
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(&v12,v30,v17,1);
    v35 = v27;
    do {
      v52 = *(char (**)[16])&v35[2];
      v51 = (unsigned int)((unsigned long)*(unsigned long *)v35 >> 0x20);
      v13 = (int)*(unsigned long *)v35;
      v54 = SUB168(*(char (*)[16])&v35[4],8);
      v53 = SUB168(*(char (*)[16])&v35[4],0);
      v35 = &v35[8];
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v12,&v13);
      v29 -= 0x20;
    } while (v29);
    v35 = NULL;
    v36 = v27;
  }
  if (v18)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v18 << 5,8);
  *(unsigned int *)&v3[4] = v45;
  *(unsigned int *)v3 = v12;
  *(unsigned long *)&v3[8] = (unsigned long)v46;
  *(unsigned long *)&v5[8] = (unsigned long)v48;
  *(unsigned long *)v5 = (unsigned long)v47;
  v18 = a3[1];
  v52 = (int *)(v18 + a3[2] * 0x60);
  v51 = (unsigned int)((unsigned long)v18 >> 0x20);
  v13 = v18;
  v30 = (unsigned long *)v3;
  v53 = (int *)v30;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtNtCs3D23YHuNlAj_7deltadb7history3dag18HistoryDeltaHeaderEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2z_6filter6FilterINtNtNtB2D_5slice4iter4IterNtB15_17HistoryDeltaBatchENCNvMsj_B13_NtB13_10HistoryDag15insert_globallys1_0ENvMs0_B13_B11_10from_deltaEE9from_iterB17_(&v14,&v13);
  if (((unsigned char *)a1)[0xdc] & 1) { // branch-flip
    v36 = &v12;
    *(unsigned __int128 *)v16 = *(char (*)[16])((long)a1 + 0xdd);
    v18 = a3[1];
    v52 = (int *)(v18 + a3[2] * 0x60);
    v51 = (unsigned int)((unsigned long)v18 >> 0x20);
    v13 = v18;
    v54 = NULL;
    *(unsigned long *)&v7[8] = 0;
    *(unsigned long *)v7 = *(unsigned long *)&v56[8];
    *(unsigned __int128 *)v56 = *(unsigned __int128 *)v7 << 0x40;
    v53 = (int *)v30;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtB2f_6filter6FilterINtNtNtB2j_5slice4iter4IterNtNtB15_7history17HistoryDeltaBatchENCNvMsj_NtB3W_3dagNtB4C_10HistoryDag15insert_globallys2_0EINtNtB2f_3map3MapINtNtNtB2j_3ops5range5RangejENCNCB4w_s3_00ENCB4w_s3_0EE9from_iterB15_(&v15,&v13);
    v30 = v43;
    (**(void **)(*(long *)(*a2 + 0x38) + 0x288))(&v12,*(unsigned long *)(*a2 + 0x30),v16,v43,v44);
    if (v12 == -1) {
      v1 = v48 != NULL;
      v19 = v47;
      v21 = v48;
      v35 = v46;
      v12 = v8;
      v45 = v9;
      v46 = v10;
      v47 = v31;
      v48 = v22;
      if (v1) goto label_10628e11c;
      goto label_10628de00;
    }
    memcpy(&v55,&v17,0x10);
    memcpy(&v56,&v49,0x10);
    v57 = v50;
    v13 = v12;
    v51 = v45;
    v53 = (int *)v47;
    v52 = (char (*)[16])v46;
    v54 = v48;
    v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v13);
    *(unsigned long *)*a0 = 0xffffffffffffffff;
    *(unsigned long *)&(*a0)[8] = v20;
    if (v15)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v15 << 5,8);
label_10628e044:
    if (v42) {
      v32 = &v41[8];
      v18 = v42;
      do {
        if (2 <= *v32)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32[-4],*v32 << 5,8);
        v32 = &v32[9];
        v18 -= 1;
      } while (v18);
    }
    if (v14) {
      v18 = v14 * 0x48;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v18,8); // crossjump-dupe
    }
  }
  else {
    *(unsigned __int128 *)v7 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
    v21 = SUB168(*(unsigned __int128 *)v7,8);
    v19 = SUB168(*(unsigned __int128 *)v7,0);
label_10628e11c:
    v18 = (long)v21 << 5;
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(&v12,v21,v17,1);
    v39 = v19;
    do {
      v52 = (int *)v39[1];
      v51 = (unsigned int)((unsigned long)*v39 >> 0x20);
      v13 = (int)*v39;
      v54 = SUB168(*(char (*)[16])&v39[2],8);
      v53 = SUB168(*(char (*)[16])&v39[2],0);
      v39 = &v39[4];
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v12,&v13);
      v18 -= 0x20;
      v10 = v46;
      v31 = v47;
      v22 = v48;
    } while (v18);
label_10628de00:
    v48 = v22;
    v47 = v31;
    v46 = v10;
    if (v35)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,(long)v35 << 5,8);
    *(unsigned int *)&v4[4] = v45;
    *(unsigned int *)v4 = v12;
    *(unsigned long *)&v4[8] = (unsigned long)v46;
    *(unsigned long *)&v6[8] = (unsigned long)v48;
    *(unsigned long *)v6 = (unsigned long)v47;
    if (v15)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v15 << 5,8);
    if (*(unsigned long *)&v5[8] || *(unsigned long *)&v6[8]) {
      v18 = a3[1];
      v52 = (long)(v18 + a3[2] * 0x60);
      v51 = (unsigned int)((unsigned long)v18 >> 0x20);
      v13 = v18;
      v53 = (unsigned long *)v3;
      v54 = v4;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend18StoredHistoryDeltaEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2D_6filter6FilterINtNtNtB2H_5slice4iter4IterNtNtB17_7history17HistoryDeltaBatchENCNvMsj_NtB4c_3dagNtB4S_10HistoryDag15insert_globallys4_0ENvYB11_INtNtB2H_7convert4FromRB4a_E4fromEE9from_iterB17_(&v15,&v13);
      *(unsigned __int128 *)v16 = *(char (*)[16])((long)a1 + 0xdd);
      *(unsigned __int128 *)v7 = *(char (*)[16])((long)a1 + 0xdd);
      v52 = SUB168(*(unsigned __int128 *)v7,8);
      v51 = SUB164(*(unsigned __int128 *)v7,4);
      v13 = SUB164(*(unsigned __int128 *)v7,0);
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuiduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&a2[1],&v13);
      (**(void **)(*(long *)(*a2 + 0x38) + 0x238))(&v12,*(unsigned long *)(*a2 + 0x30),v16,v43,v44);
      if (v12 != -1) {
        memcpy(&v55,&v17,0x10);
        memcpy(&v56,&v49,0x10);
        v57 = v50;
        *(char (*)[16])&v36[0x1a] = *(char (*)[16])&v36[2];
        v54 = v48;
        v13 = v12;
        v51 = v45;
        v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v13);
        *(unsigned long *)*a0 = 0xffffffffffffffff;
        *(unsigned long *)&(*a0)[8] = v20;
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend18StoredHistoryDeltaENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v15);
        if (v15)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v15 * 0xa8,8);
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(v4);
        goto label_10628e044;
      }
      if (v46)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,(long)v46 << 5,8);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend18StoredHistoryDeltaENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v15);
      if (v15)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v15 * 0xa8,8);
    }
    if (v42) {
      v18 = v42 * 0x48;
      v30 = v41;
      do {
        v31 = &v30[9];
        __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag20update_max_timestamp(a1,*v30);
        v18 -= 0x48;
        v30 = v31;
      } while (v18);
    }
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag37initialize_available_timeline_origins(a1);
    *(unsigned long *)&v2[8] = (unsigned long)v41;
    *(unsigned long *)v2 = v14;
    *a0 = *(unsigned __int128 *)v2;
    *(long *)a0[1] = v42;
    v18 = *(unsigned long *)&v4[8] * 0x21 + 0x29;
    if (*(unsigned long *)&v4[8] && v18) {
      v41 = (unsigned long *)(*(unsigned long *)v4 + *(unsigned long *)&v4[8] * -0x20 + -0x20);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v18,8);
    }
  }
  if ((*(unsigned long *)&v3[8]) && (v18 = *(unsigned long *)&v3[8] * 0x21 + 0x29, v18))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v3 + *(unsigned long *)&v3[8] * -0x20 + -0x20,v18,8);
label_10628dbec:
  v18 = a3[2];
  if (v18) {
    v29 = 0;
    v33 = a3[1];
    do {
      v37 = (long *)(v33 + v29 * 0x60);
      if (2 <= (unsigned long)v37[0xb])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37[7],v37[0xb] << 5,8);
      v38 = v37[2];
      if (v38) {
        v28 = v37[1];
        do {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEBF_(v28);
          v28 += 0x110;
          v38 -= 1;
        } while (v38);
      }
      if (*v37)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37[1],*v37 * 0x110,8);
      v29 += 1;
    } while (v29 != v18);
  }
  if (!*a3)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3[1],*a3 * 0x60,8);
  return;
label_10628e16c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v34);
  v22 = (char *)CONCAT44(v51,v13);
label_10628e178:
  v51 = (unsigned int)((unsigned long)v22 >> 0x20);
  v13 = (int)v22;
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchNCINvMB6_SBT_20sort_unstable_by_keyNtBV_12DeltaBatchIdNCNvMsj_NtBV_3dagNtB2K_10HistoryDag15insert_globally0E0EBX_(v35,v34,&v13);
  v22 = (char *)CONCAT44(v51,v13);
  goto label_10628dcbc;
}
