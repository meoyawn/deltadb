// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::create_language_model_registry
// Address: 0x101e941f0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsf6Ugp14WWaS_9delta_app30create_language_model_registry(struct_24 *a0,unsigned int *a1,void *a2) // return-dupe x2
{
  long v1; // x10
  unsigned int *v2; // x9
  long v3; // x10 | x12 | x9
  bool v4; // tmp
  unsigned int v5; // w10
  char v6 [16]; // q0 | q3 | ram 0x107de0750 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x4e0 | stack - 0xf0 | x1:x0
  char v7 [16]; // q1 | stack - 0x18c | stack - 0x190
  char v8 [16]; // q0 | stack - 0x180
  struct_16 v9; // q1 | stack - 0xc8 | stack - 0xd0
  char v10 [16]; // d0 | q0 | stack - 0x480 | stack - 0x86 | stack - 0x87 | stack - 0x88
  void *v11; // stack - 0x188 | stack - 0x80
  char v12 [8]; // stack - 0x4c0
  unsigned int v13; // stack - 0x420
  char v14 [16]; // q0 | stack - 0x4a0
  unsigned int v15; // stack - 0x100 | stack - 0x190 | stack - 0x420 | stack - 0x90 | w25 | w26
  unsigned int v16; // stack - 0x190 | stack - 0x90 | w26
  void *v17; // d1 | stack - 0x148 | stack - 0x170 | stack - 0x190 | x1 | x19 | x23 | x8
  void *v18; // stack - 0x188 | stack - 0x418 | stack - 0x440 | stack - 0x80 | x9
  char v19 [16]; // d0 | q0 | ram 0x1095fa8b0 | stack - 0xe0 | x8
  char v20 [32]; // q1 | q2 | stack - 0x120 | stack - 0x3f0 | stack - 0x400
  unsigned int v21; // stack - 0x1b0 | w22
  char v22 [16]; // q1 | stack - 0xb0
  unsigned int v23; // stack - 0x100 | stack - 0x190 | w25
  long v24; // tmp_ldxn | x12 | x8 | x9
  void *v25; // x0 | x21
  struct_16 *v26; // x0
  char (*v27)[16]; // x0
  unsigned long v28; // x1
  unsigned long v29; // x1
  unsigned long v30; // x1
  unsigned long v31; // x1
  unsigned long v32; // x1
  long *v33; // x0 | x25 | x8
  long v34; // d0 | stack - 0x178 | stack - 0x180 | stack - 0x408 | stack - 0x78 | stack - 0x88 | stack - 0xd0 | stack - 0xf8 | tmp_ldxn | x0 | x12 | x23 | x24 | x26 | x8 | x9
  unsigned int *v35; // x21 | x8 | x9
  unsigned long v36; // x24 | x8
  unsigned int *v37; // x0 | x22
  unsigned long v38; // x1 | x23
  unsigned long *v39; // x1 | x20 | x21 | x23 | x26 | x8 | x9
  void *v40; // stack - 0x148 | stack - 0x190 | x23
  unsigned long v41; // x24
  unsigned long v42; // x24 | x8
  long *v43; // x0 | x25 | x8
  unsigned int v44; // stack - 0x190 | stack - 0x90 | w10 | w26
  unsigned int *v45; // x0 | x22 | x27 | x9
  unsigned int *v46; // x28
  long v47; // xzr
  char v48 [16]; // q0 | q1 | q3 | ram 0x107de0740 | ram 0x107de0770 | stack - 0x188 | stack - 0x1a0 | stack - 0x4d0 | stack - 0x80
  long v49; // stack - 0x4b8 | x0
  char v50 [16]; // q1 | stack - 0x490
  long v51; // stack - 0x470 | stack - 0x78 | x8 | x9
  char v52 [16]; // q0 | stack - 0x190 | stack - 0x460 | stack - 0x4a0
  char v53 [16]; // q1 | stack - 0x180 | stack - 0x450 | stack - 0x490
  void *v54; // stack - 0x440
  long v55; // q0 | stack - 0x438 | stack - 0x478
  long v56; // stack - 0x430 | stack - 0x470 | x8 | x9
  unsigned int v57; // stack - 0x41c
  void *v58; // stack - 0x418 | x9
  long v59; // stack - 0x410
  long v60; // d0 | stack - 0x408
  unsigned long v61; // d0 | stack - 0x170 | stack - 0x400
  unsigned long v62; // q0 | stack - 0x168 | stack - 0x3f8
  unsigned long v63; // d1 | stack - 0x160 | stack - 0x3f0
  long v64; // q1 | stack - 0x158 | stack - 0x3e8 | x0
  long v65; // stack - 0x3e0 | x1 | x8
  unsigned int v66; // stack - 0x1ac | w21
  long v67; // stack - 0x1a8 | x8
  unsigned long v68; // stack - 0x1a0
  unsigned long v69; // stack - 0x198 | x8
  unsigned int v70; // stack - 0x18c | stack - 0x41c | stack - 0x8c | stack - 0xfc | w24 | w25
  long v71; // stack - 0x180 | stack - 0x410 | stack - 0x438 | stack - 0x78 | x0
  void *v72; // d0 | stack - 0x178 | stack - 0x80 | x8
  char v73 [16]; // d0 | q0 | q1 | stack - 0x140 | stack - 0x168 | stack - 0x170 | stack - 0x3f8 | stack - 0x400 | stack - 0xb0
  char v74 [16]; // d1 | q1 | q2 | stack - 0x130 | stack - 0x158 | stack - 0x160 | stack - 0x3e8 | stack - 0x3f0 | stack - 0xa0
  long v75; // stack - 0x150 | stack - 0x3e0 | x8
  unsigned long v76; // q1 | stack - 0x140 | stack - 0x168
  void *v77; // stack - 0x138 | stack - 0x418 | x0
  long v78; // stack - 0x130 | stack - 0x410
  long v79; // stack - 0x128 | stack - 0x408
  unsigned int v80; // stack - 0x18c | stack - 0xfc | w24
  long v81; // stack - 0xf8 | x8
  unsigned long v82; // stack - 0xf0
  void *v83; // stack - 0xe8 | x8
  long v84; // ram 0x1095fa8c0 | stack - 0xd0 | x24 | x8
  unsigned long v85; // stack - 0xc8
  struct_16 v86; // q0 | stack - 0xc0
  char v87 [16]; // q2 | stack - 0xa0
  unsigned int v88; // stack - 0x18c | stack - 0x8c | w25
  char v89; // stack - 0x88 | w0
  char v90; // stack - 0x87
  undefined6 v91; // stack - 0x86
  void *v92; // stack - 0x188 | stack - 0x80 | stack - 0xe8 | x8
  long v93; // stack - 0x180 | stack - 0x78 | x8
  
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,a1);
  v40 = (void *)(unsigned long)*a1;
  v42 = a1[1];
  *(unsigned __int128 *)v6 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner((long)a2 + 0x28,v40,v42);
  if (!SUB168(*(unsigned __int128 *)v6,0)) {
label_101e94dc4:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",4,"delta_app::cloud_session::CloudSessiondelta_app::model_providers::open_ai_subscribed::OpenAiSubscribedModelProviderdelta_app::model_providers::grok::GrokModelProviderdelta_app::model_providers::grok::auth::State",0x26,s_1095fa3b8);
    (*(void *)SoftwareBreakpoint(1,0x101e94dec))(); // jump-as-call, return-dupe
    return;
  }
  v45 = (unsigned int *)0x22a9e62a4aef519b;
  (**(void **)(SUB168(*(unsigned __int128 *)v6,8) + 0x18))(&v13);
  if (v58 != (void *)0x22a9e62a4aef519b || CONCAT44(v57,v13) != 0x24dcddb6fbfbadb6) goto label_101e94dc4;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v14,SUB168(*(unsigned __int128 *)v6,0) + 0x220);
  ((long *)a2)[0xad] = ((long *)a2)[0xad] + 1;
  v37 = ((unsigned int **)a2)[9];
  v35 = &v37[4];
  if (*(long *)v35) { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(&v37[4],v28,0xffffffff);
    v43 = *(long **)&v37[10];
    v33 = (long *)(unsigned long)v37[0xc];
    if (v43 <= v33) {
label_101e9430c:
      if ((long *)0xfffffffe < v43) goto label_101e94da0;
      if (v43 == *(long **)&v37[6])
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&v37[6]);
      v39 = (unsigned long *)(*(long *)&v37[8] + (long)v43 * 0x10);
      v44 = 1;
      *v39 = 1;
      *(unsigned int *)&v39[1] = 1;
      *(long *)&v37[10] = (long)v43 + 1;
      v37[0xc] = (int)v43 + 1;
      goto label_101e94350;
    }
  }
  else {
    v35[0] = 8;
    v35[1] = 0;
    v43 = *(long **)&v37[10];
    v33 = (long *)(unsigned long)v37[0xc];
    if (v43 <= v33) goto label_101e9430c;
  }
  v45 = (unsigned int *)(*(long *)&v37[8] + (long)v33 * 0x10);
  v44 = v45[2] | 1;
  v37[0xc] = *v45;
  v45[0] = 1;
  v45[1] = 0;
  v45[2] = v44;
  v43 = v33;
label_101e94350:
  v37[0xd] = v37[0xd] + 1;
  v45 = &v37[4];
  if (*(long *)v45 == 8) {
    *(long *)v45 = v47;
    goto label_101e94370;
  }
label_101e945f8:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v45,0);
label_101e94370:
  v46 = &v15;
  v34 = ((long *)a2)[9];
  while( true ) {
    v24 = *(long *)(v34 + 8);
    while (v24 != -1) {
      if (v24 < 0) goto label_101e94920;
      v1 = v24 + 1;
      v3 = *(long *)(v34 + 8);
      v4 = v3 == v24;
      v24 = v3;
      if (v4) {
        *(long *)(v34 + 8) = v1;
        v37 = &v16;
        v91 = (undefined6)((unsigned long)v34 >> 0x10);
        v90 = (char)((unsigned long)v34 >> 8);
        v89 = (char)v34;
        memcpy(&v48,&dat_107de0740,0x10);
        v93 = SUB168(dat_107de0740,8);
        v34 = v93;
        v92 = SUB168(dat_107de0740,0);
        v11 = v92;
        v16 = v44;
        v88 = (int)v43;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v17,&v16);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v18,&v16);
        v70 = (unsigned int)((unsigned long)a2 >> 0x20);
        v15 = (unsigned int)a2;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,a1);
        *(unsigned __int128 *)v6 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner((long)a2 + 0x28,v40,v42);
        a1 = SUB168(*(unsigned __int128 *)v6,0);
        if (!a1) goto label_101e94dc4;
        (**(void **)(SUB168(*(unsigned __int128 *)v6,8) + 0x18))(&v13);
        if (v58 != (void *)0x22a9e62a4aef519b || CONCAT44(v57,v13) != 0x24dcddb6fbfbadb6) goto label_101e94dc4;
        v24 = **(long **)&a1[0x80];
        **(long **)&a1[0x80] = v24 + 1;
        if (v24 < 0) {
          (*(void *)SoftwareBreakpoint(1,0x101e94dec))();
          return;
        }
        __RNvMs_NtNtCsf6Ugp14WWaS_9delta_app15model_providers18open_ai_subscribedNtB4_29OpenAiSubscribedModelProvider3new(&v13,v19,*(unsigned long *)&a1[0x80],*(unsigned long *)&a1[0x82],&v15);
        if (v71 != -1) {
          v24 = *(long *)(v71 + 8);
          *(long *)(v71 + 8) = v24 + -1;
          LORelease();
          if (v24 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,0x50,8);
          }
        }
        if (((long *)a2)[0x29]) // branch-flip
          v72 = *(void **)(((long *)a2)[0x28] + ((long *)a2)[0x29] * 8 + -8);
        else {
          v72 = NULL;
        }
        *(unsigned long *)&v74[8] = v78;
        *(unsigned long *)v74 = (unsigned long)v77;
        *(unsigned long *)&v73[8] = v76;
        *(unsigned long *)v73 = (unsigned long)v17;
        v15 = 5;
        v18 = v11;
        v71 = v34;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a2,&v15);
        v10[1] = v90;
        v10[0] = v89;
        memcpy(&v10[2],&v91,6);
        *(unsigned long *)&v10[8] = (unsigned long)v92;
        v51 = v93;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsf6Ugp14WWaS_9delta_app((long)a2 + 0x58,v44,v43);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v25 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x270,0x10);
        if (!v25) {
          v45 = (unsigned int *)__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x270);
          goto label_101e945f8;
        }
        memcpy(v25,&v13,0x270);
        *(unsigned __int128 *)v6 = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsf6Ugp14WWaS_9delta_app((long)a2 + 0x28,v44,v43,v25,0x1095fa490);
        v39 = SUB168(*(unsigned __int128 *)v6,8);
        v45 = SUB168(*(unsigned __int128 *)v6,0);
        if (v45) {
          if ((void *)*v39) {
            (*(void *)*v39)();
            v37 = v45;
          }
          if (v39[1])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v39[1],v39[2]);
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a2);
        memcpy(&v53,&v50,0x10);
        v54 = (void *)*(unsigned long *)v10;
        v55 = *(unsigned long *)&v10[8];
        v56 = v51;
        memcpy(&v52,&v14,0x10);
        ((long *)a2)[0xad] = ((long *)a2)[0xad] + 1;
        v45 = ((unsigned int **)a2)[9];
        v35 = &v45[4];
        if (*(long *)v35) { // branch-flip
          __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(&v45[4],v29,0xffffffff);
          a1 = *(unsigned int **)&v45[10];
          v35 = (unsigned int *)(unsigned long)v45[0xc];
          if (a1 <= v35) goto label_101e94620;
label_101e945c0:
          v2 = (unsigned int *)(*(long *)&v45[8] + (long)v35 * 0x10);
          v5 = v2[2];
          v37 = (unsigned int *)(unsigned long)(v5 | 1);
          v45[0xc] = *v2;
          v2[0] = 1;
          v2[1] = 0;
          v2[2] = v5 | 1;
          a1 = v35;
        }
        else {
          v35[0] = 8;
          v35[1] = 0;
          a1 = *(unsigned int **)&v45[10];
          v35 = (unsigned int *)(unsigned long)v45[0xc];
          if (v35 < a1) goto label_101e945c0;
label_101e94620:
          if ((unsigned int *)0xfffffffe < a1) goto label_101e94da0;
          if (a1 == *(unsigned int **)&v45[6])
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&v45[6]);
          v39 = (unsigned long *)(*(long *)&v45[8] + (long)a1 * 0x10);
          v37 = (unsigned int *)0x1;
          *v39 = 1;
          *(unsigned int *)&v39[1] = 1;
          *(long *)&v45[10] = (long)a1 + 1;
          v45[0xc] = (int)a1 + 1;
        }
        v45[0xd] = v45[0xd] + 1;
        v45 = &v45[4];
        if (*(long *)v45 == 8) {
          *(long *)v45 = v47;
          goto label_101e94684;
        }
        goto label_101e9494c;
      }
    }
    InstructionSynchronizationBarrier();
  }
label_101e9494c:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v45,0);
label_101e94684:
  v67 = ((long *)a2)[9];
  v45 = &v13;
label_101e94694:
  v34 = *(long *)(v67 + 8);
  do {
    if (v34 == -1) goto label_101e94690;
    if (v34 < 0) goto label_101e94920;
    v3 = v34 + 1;
    v24 = *(long *)(v67 + 8);
    v4 = v24 != v34;
    v34 = v24;
  } while (v4);
  *(long *)(v67 + 8) = v3;
  v21 = SUB84(v37,0);
  v66 = SUB84(a1,0);
  memcpy(&v48,&dat_107de0770,0x10);
  v69 = SUB168(dat_107de0770,8);
  v68 = SUB168(dat_107de0770,0);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,&v21);
  v71 = v55;
  v18 = v54;
  v72 = (void *)v56;
  v15 = v44;
  v70 = (int)v43;
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v13,&v21);
  v76 = CONCAT44(v57,v13);
  v77 = v58;
  v79 = v60;
  v78 = v59;
  v17 = a2;
  v43 = (long *)(*dat_1099fcff8)();
  if (*(char *)&v43[2] != '\x01') { // branch-flip
    *(unsigned __int128 *)v6 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v65 = SUB168(*(unsigned __int128 *)v6,8);
    v64 = SUB168(*(unsigned __int128 *)v6,0);
    v43[1] = v65;
    *(char *)&v43[2] = 1;
  }
  else {
    v64 = *v43;
    v65 = v43[1];
  }
  *v43 = v64 + 1;
  v57 = 0;
  v13 = 0;
  v58 = (void *)0x8;
  v61 = SUB168(dat_1095fa540,8);
  v60 = SUB168(dat_1095fa540,0);
  v63 = SUB168(dat_1095fa550,8);
  v62 = SUB168(dat_1095fa550,0);
  v59 = 0;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,v12);
  __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtNtCsf6Ugp14WWaS_9delta_app15model_providers19ModelProviderHandleNtNtB1G_13cloud_session12CloudSessionEEB1G_(&v13,v19,&v17);
  __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtNtCsf6Ugp14WWaS_9delta_app15model_providers19ModelProviderHandleNtNtB1E_18open_ai_subscribed29OpenAiSubscribedModelProviderEEB1G_(&v13,&v15,&v17);
  *(unsigned __int128 *)v6 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner((long)v17 + 0x28,v40,v42);
  v34 = SUB168(*(unsigned __int128 *)v6,0);
  if (!v34) goto label_101e94dc4;
  (**(void **)(SUB168(*(unsigned __int128 *)v6,8) + 0x18))(&v15);
  if (v18 != (void *)0x22a9e62a4aef519b || CONCAT44(v70,v15) != 0x24dcddb6fbfbadb6) goto label_101e94dc4;
  v24 = **(long **)(v34 + 0x200);
  **(long **)(v34 + 0x200) = v24 + 1;
  if (v24 < 0) {
    (*(void *)SoftwareBreakpoint(1,0x101e94dec))();
    return;
  }
  v41 = *(unsigned long *)(v34 + 0x200);
  v38 = *(unsigned long *)(v34 + 0x208);
  v18 = SUB168(*(unsigned __int128 *)v52,8);
  v70 = SUB164(*(unsigned __int128 *)v52,4);
  v15 = SUB164(*(unsigned __int128 *)v52,0);
  v72 = SUB168(*(unsigned __int128 *)v53,8);
  v71 = SUB168(*(unsigned __int128 *)v53,0);
  __RNvNtCs5yj3heXl1W2_12delta_common13feature_flags6global(v17);
  v89 = __RNvMNtCs5yj3heXl1W2_12delta_common13feature_flagsNtB2_12FeatureFlags17baseten_available();
  v88 = 0;
  v16 = 0;
  v90 = 0;
  __RNvNtCshdRJxU4jLHg_21delta_model_providers12registration27register_settings_providers(v19,&v13,v41,v38,&v15,&v16,&v17);
  v38 = v30;
  if (v84) {
    v39 = (unsigned long *)(*(unsigned long *)&v19[8] + 8);
    v43 = (long *)0xffffffffffffffff;
    v34 = v84;
    do {
      if (0x19 <= *(unsigned char *)&v39[-1]) {
        v24 = *(long *)*v39;
        *(long *)*v39 = v24 + -1;
        LORelease();
        if (v24 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v39);
          v38 = v31;
        }
      }
      v39 = &v39[3];
      v34 -= 1;
    } while (v34);
  }
  if (*(unsigned long *)v19) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v19[8],*(unsigned long *)v19 * 0x18,8);
    v38 = v32;
  }
  v40 = v17;
  ((long *)v17)[0xad] = ((long *)v17)[0xad] + 1;
  v34 = ((long *)v17)[9];
  if (*(long *)(v34 + 0x10)) { // branch-flip
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(v34 + 0x10,v38,0xffffffff);
    v42 = *(unsigned long *)(v34 + 0x28);
    v36 = *(unsigned int *)(v34 + 0x30);
    if (v42 <= v36) goto label_101e94988;
label_101e948f4:
    v39 = (unsigned long *)(*(long *)(v34 + 0x20) + v36 * 0x10);
    v44 = *(unsigned int *)&v39[1];
    v43 = (long *)(unsigned long)(v44 | 1);
    *(unsigned int *)(v34 + 0x30) = *(unsigned int *)v39;
    *v39 = 1;
    *(unsigned int *)&v39[1] = v44 | 1;
    v42 = v36;
  }
  else {
    *(long *)(v34 + 0x10) = 8;
    v42 = *(unsigned long *)(v34 + 0x28);
    v36 = *(unsigned int *)(v34 + 0x30);
    if (v36 < v42) goto label_101e948f4;
label_101e94988:
    if (0xfffffffe < v42) goto label_101e94da0;
    if (v42 == *(unsigned long *)(v34 + 0x18))
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(v34 + 0x18);
    v39 = (unsigned long *)(*(long *)(v34 + 0x20) + v42 * 0x10);
    v43 = (long *)0x1;
    *v39 = 1;
    *(unsigned int *)&v39[1] = 1;
    *(unsigned long *)(v34 + 0x28) = v42 + 1;
    *(int *)(v34 + 0x30) = (int)v42 + 1;
  }
  *(int *)(v34 + 0x34) = *(int *)(v34 + 0x34) + 1;
  v33 = (long *)(v34 + 0x10);
  if (*v33 == 8) {
    *v33 = v47;
    goto label_101e949ec;
  }
label_101e94db8:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v33,0);
label_101e949ec:
  memcpy(&v6,&dat_107de0750,0x10);
  v34 = ((long *)v40)[9];
  while( true ) {
    v24 = *(long *)(v34 + 8);
label_101e949fc:
    if (v24 != -1) {
      if (0 <= v24) goto label_101e94a08;
      v70 = 1;
      v15 = 0x95faac0;
      v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10938b026,&v15,0x1095faad0);
label_101e94d88:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
      goto label_101e94d94;
    }
    InstructionSynchronizationBarrier();
  }
label_101e94690:
  InstructionSynchronizationBarrier();
  goto label_101e94694;
label_101e94920:
  v57 = 1;
  v13 = 0x95faac0;
  v58 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
  v45 = (unsigned int *)__RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10938b026,&v13,0x1095faad0);
  goto label_101e9494c;
label_101e94a08:
  v1 = v24 + 1;
  v3 = *(long *)(v34 + 8);
  v4 = v3 != v24;
  v24 = v3;
  if (v4) goto label_101e949fc;
  *(long *)(v34 + 8) = v1;
  v83 = SUB168(dat_107de0750,8);
  v82 = SUB168(dat_107de0750,0);
  v23 = (unsigned int)v43;
  v80 = (int)v42;
  v81 = v34;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v22,&v23);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v18,&v23);
  v70 = (unsigned int)((unsigned long)v40 >> 0x20);
  v15 = (unsigned int)v40;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v16,v12);
  __RNvMs_NtNtCsf6Ugp14WWaS_9delta_app15model_providers4grokNtB4_17GrokModelProvider3new(v19,&v16,&v15);
  if (v71 != -1) {
    v34 = *(long *)(v71 + 8);
    *(long *)(v71 + 8) = v34 + -1;
    LORelease();
    if (v34 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,0x50,8);
    }
  }
  if (((long *)v40)[0x29]) // branch-flip
    v34 = *(long *)(((long *)v40)[0x28] + ((long *)v40)[0x29] * 8 + -8);
  else {
    v34 = 0;
  }
  memcpy(&v73,&v22,0x10);
  memcpy(&v74,&v87,0x10);
  *(char (*)[16])&v46[2] = *(unsigned __int128 *)v6;
  v15 = 5;
  v72 = (void *)v34;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v40,&v15);
  v91 = (undefined6)((unsigned long)v82 >> 0x10);
  v90 = (char)((unsigned long)v82 >> 8);
  v89 = (char)v82;
  v88 = (unsigned int)((unsigned long)v81 >> 0x20);
  v16 = v81;
  v92 = v83;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsf6Ugp14WWaS_9delta_app((long)v40 + 0x58,v43,v42);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v26 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
  if (!v26) goto label_101e94d88;
  v9.field_0x8 = v85;
  v9.field_0x0 = v84;
  v26->field_0x0 = *(unsigned long *)v19;
  v26->field_0x8 = *(unsigned long *)&v19[8];
  v26[1] = v9;
  v26[2] = v86;
  *(unsigned __int128 *)v6 = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsf6Ugp14WWaS_9delta_app((long)v40 + 0x28,v43,v42,v26,0x1095fa4b0);
  v39 = SUB168(*(unsigned __int128 *)v6,8);
  if (SUB168(*(unsigned __int128 *)v6,0)) {
    if ((void *)*v39) {
      (*(void *)*v39)();
      v45 = &v13;
    }
    if (v39[1])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(*(unsigned __int128 *)v6,0),v39[1],v39[2]);
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v40);
  *(unsigned long *)&v46[2] = CONCAT44(v88,v16);
  *(unsigned long *)&v46[4] = CONCAT62(v91,CONCAT11(v90,v89));
  v72 = v92;
  memcpy(&v19,&dat_1095fa8b0,0x10);
  v84 = dat_1095fa8c0;
  v15 = (unsigned int)v43;
  v70 = (int)v42;
  __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry23register_provider_afterINtNtCsf6Ugp14WWaS_9delta_app15model_providers19ModelProviderHandleNtNtB1K_4grok17GrokModelProviderEEB1M_(&v13,&v15,v19,&v17);
  *(unsigned long *)&v73[8] = v62;
  *(unsigned long *)v73 = v61;
  *(unsigned long *)&v74[8] = v64;
  *(unsigned long *)v74 = v63;
  v75 = v65;
  v18 = v58;
  v70 = v57;
  v15 = v13;
  v72 = (void *)v60;
  v71 = v59;
  if (v77 != (void *)0xffffffffffffffff) {
    v34 = *(long *)&v77[8];
    *(long *)&v77[8] = v34 + -1;
    LORelease();
    if (v34 == 1) {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,0x50,8);
    }
  }
  if (((long *)a2)[0x29]) // branch-flip
    v34 = *(long *)(((long *)a2)[0x28] + ((long *)a2)[0x29] * 8 + -8);
  else {
    v34 = 0;
  }
  v62 = SUB168(*(unsigned __int128 *)v20,8);
  v61 = (unsigned long)*(unsigned __int128 *)v20;
  v64 = SUB168(*(unsigned __int128 *)&v20[0x10],8);
  v63 = (unsigned long)*(unsigned __int128 *)&v20[0x10];
  *(char (*)[16])&v45[2] = *(unsigned __int128 *)v48;
  v13 = 5;
  v60 = v34;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a2,&v13);
  *(unsigned long *)&v6[8] = v68;
  *(unsigned long *)v6 = v67;
  *&a0->field_0x8 = *(unsigned __int128 *)v6;
  a0->field_0x18 = v69;
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsf6Ugp14WWaS_9delta_app((long)a2 + 0x58,v37,a1);
  a0->field_0x0 = (int)v37;
  a0->field_0x4 = (int)a1;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v27 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
  if (v27) {
    *(unsigned long *)v27[2] = *(unsigned long *)v73;
    *(unsigned long *)&v27[2][8] = *(unsigned long *)&v73[8];
    *(unsigned long *)v27[3] = *(unsigned long *)v74;
    *(unsigned long *)&v27[3][8] = *(unsigned long *)&v74[8];
    *(long *)v27[4] = v75;
    *(unsigned int *)&v7[4] = v70;
    *(unsigned int *)v7 = v15;
    *(unsigned long *)&v7[8] = (unsigned long)v18;
    *(unsigned long *)&v8[8] = (unsigned long)v72;
    *(unsigned long *)v8 = v71;
    *v27 = *(unsigned __int128 *)v7;
    v27[1] = *(unsigned __int128 *)v8;
    *(unsigned __int128 *)v6 = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsf6Ugp14WWaS_9delta_app((long)a2 + 0x28,v37,a1,v27,0x1095fa410);
    v39 = SUB168(*(unsigned __int128 *)v6,8);
    if (SUB168(*(unsigned __int128 *)v6,0)) {
      if ((void *)*v39)
        (*(void *)*v39)();
      if (v39[1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(*(unsigned __int128 *)v6,0),v39[1],v39[2]);
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a2);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v12);
    if (v49 == -1)
      return;
    v34 = *(long *)(v49 + 8);
    *(long *)(v49 + 8) = v34 + -1;
    LORelease();
    if (v34 != 1)
      return;
    DataMemoryBarrier(2,1);
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,0x50,8);
    return;
  }
label_101e94d94:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
label_101e94da0:
  v33 = (long *)__RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(0x107dd692e,0xf,0x1095f07f0);
  goto label_101e94db8;
}
