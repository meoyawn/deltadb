// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::agent_profile_migration::apply_import
// Address: 0x104ab8e88; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCse8sEpx4w0MC_14delta_settings23agent_profile_migration12apply_import(void *a0,long *a1) // early-return
{
  char v1; // w8 | w9
  unsigned long **v2; // x26 | x27 | x8
  unsigned long *******v3; // stack - 0x360 | x21 | x26 | x8
  unsigned long *****v4; // stack - 0x340 | stack - 0x350 | x2 | x21 | x8
  long v5; // x28 | x8
  unsigned long ******v6; // stack - 0x380 | x2 | x23 | x8
  long v7; // stack - 0x340 | stack - 0x6c0 | x8
  unsigned long *****v8; // x8
  unsigned long *v9; // x2 | x8
  unsigned long ******v10; // x8
  unsigned char v11; // w9
  unsigned short v12; // w19 | w23 | w24 | w25 | w26 | w28
  char v13 [16]; // q0
  char v14 [16]; // stack - 0x328
  char v15 [16]; // stack - 0x328
  unsigned long ***v16; // stack - 0x320
  unsigned long ***v17; // stack - 0x338 | x24 | x26
  unsigned long *******v18; // stack - 0x378 | x19 | x25 | x28
  char v19 [176]; // stack - 0x680
  unsigned long v20; // stack - 0x3f0 | x9
  unsigned long *****v21; // d0 | stack - 0x330 | stack - 0x340 | stack - 0x350 | x11 | x21 | x8 | x9
  unsigned long **v22; // stack - 0x690 | stack - 0xc0 | x10 | x19 | x22 | x9
  unsigned long ****v23; // d0 | stack - 0x3b8 | stack - 0x3d8 | x1 | x11 | x8 | x9
  long v24; // stack - 0x88 | x25
  long *v25; // stack - 0x3e8 | stack - 0xa8 | x20 | x8
  unsigned long ******v26; // stack - 0x380 | stack - 0x3a0 | stack - 0x3c0 | x1 | x10
  unsigned long *******v27; // stack - 0x4e8 | x25 | x26
  char v28 [16]; // q0 | stack - 0x390 | stack - 0x3d0 | stack - 0x568
  int v29; // w0
  long v30; // stack - 0x698 | stack - 0x80 | x0 | x1 | x19 | x21 | x27 | x8
  unsigned long **v31; // stack - 0x690 | stack - 0xc0 | x0 | x10 | x19 | x21 | x9
  unsigned long v32; // stack - 0x398 | stack - 0x6a0 | stack - 0xb0 | x0 | x19 | x8
  unsigned long ****v33; // stack - 0x350 | stack - 0x6a0 | x1 | x8 | x9
  unsigned long **v34; // x26 | x27 | x8
  unsigned long *******v35; // x21 | x26 | x8
  long v36; // stack - 0x328 | stack - 0x6b0 | x11 | x8
  long v37; // stack - 0x6b8 | stack - 0x78 | x12 | x8
  unsigned long **v38; // stack - 0x330 | stack - 0x348 | stack - 0xc0 | x19 | x22
  unsigned long *******v39; // stack - 0x378 | x19 | x28
  long *v40; // stack - 0x3e8 | stack - 0xa0 | x20 | x8
  long *v41; // stack - 0xa0 | x20 | x8
  unsigned long *****v42; // stack - 0x340 | stack - 0x350 | stack - 0xb8 | x20 | x21
  char *v43; // x22 | x8 | x9
  unsigned long ***v44; // stack - 0x348 | stack - 0x388 | stack - 0x6a8 | x10 | x22 | x8
  long *v45; // stack - 0x6d0 | stack - 0x90 | x23
  long v46; // x0 | x23
  unsigned long ***v47; // stack - 0x320 | stack - 0x338 | stack - 0x390 | stack - 0x570 | stack - 0x6d8 | x10 | x20 | x23 | x24 | x9
  unsigned long ******v48; // stack - 0x338 | stack - 0x380 | stack - 0x3c0 | stack - 0x6c8 | x1 | x23 | x24
  unsigned long ***v49; // stack - 0x338 | x24
  unsigned long ******v50; // stack - 0x380 | stack - 0x4e0 | x24 | x27
  long v51; // stack - 0x540 | stack - 0x88 | x0 | x1 | x19 | x20 | x24 | x25 | x27
  unsigned long *******v52; // stack - 0x330 | stack - 0x370 | stack - 0x388 | stack - 0x3b8 | stack - 0x4e8 | stack - 0x690 | x0 | x19 | x25 | x26 | x8
  unsigned long v53; // stack - 0x530 | stack - 0x700 | x8 | x9
  long v54; // stack - 0x540 | stack - 0x6f8 | x1 | x9
  unsigned long v55; // stack - 0x538 | stack - 0x6f0 | x0 | x8
  unsigned long *****v56; // stack - 0x340 | stack - 0x688 | stack - 0xb8 | x8 | x9
  unsigned long ***v57; // stack - 0x340 | stack - 0x5d0 | x8
  unsigned long ***v58; // stack - 0x338 | stack - 0x5c8 | x9
  unsigned long ***v59; // stack - 0x5c0 | x10
  unsigned long ***v60; // stack - 0x570 | stack - 0x6d8 | x10 | x9
  char v61 [16]; // q0 | stack - 0x568
  unsigned long ******v62; // d1 | stack - 0x558
  unsigned long *******v63; // q1 | stack - 0x550
  unsigned long *******v64; // stack - 0x548 | x9
  long v65; // stack - 0x540 | x1
  unsigned long v66; // stack - 0x538 | x0
  unsigned long v67; // stack - 0x530 | x9
  unsigned long ******v68; // stack - 0x4e0 | x24 | x27
  long *v69; // stack - 0x3e8 | stack - 0xa0 | x20 | x8
  long v70; // stack - 0x3e0 | x10
  unsigned long v71; // q0 | stack - 0x3d0
  unsigned long **v72; // stack - 0x3a8 | stack - 0x3c8 | stack - 0x690 | stack - 0xc0 | x10 | x9
  unsigned long *******v73; // stack - 0x378 | stack - 0x3b8 | x0
  unsigned long *******v74; // stack - 0x370 | stack - 0x3b0 | x8
  unsigned long **v75; // stack - 0x3a8 | stack - 0x3c8 | stack - 0x690 | stack - 0xc0 | x10 | x8 | x9
  unsigned long *****v76; // stack - 0x3a0 | stack - 0x698 | stack - 0xb8 | x11 | x8
  long v77; // stack - 0x398 | stack - 0x6a0 | stack - 0xb0 | x8
  unsigned long ******v78; // d1 | stack - 0x380 | stack - 0x4e0 | stack - 0x558 | x23 | x24 | x27
  unsigned long *******v79; // q1 | stack - 0x378 | stack - 0x550 | x19 | x28
  unsigned long *******v80; // stack - 0x370 | stack - 0x378 | stack - 0x388 | stack - 0x4e8 | stack - 0x548 | stack - 0x688 | x25 | x26 | x8 | x9
  unsigned long v81; // stack - 0x368
  unsigned long *******v82; // stack - 0x360 | stack - 0x378 | x19 | x25 | x28
  unsigned long ***v83; // q0 | stack - 0x348
  char v84 [16]; // q1 | stack - 0x338 | stack - 0x340 | stack - 0x350 | stack - 0x5c8 | stack - 0x688 | stack - 0xb8 | x20 | x21 | x23 | x24 | x8 | x9
  char v85 [16]; // q0 | stack - 0x328 | stack - 0x330 | stack - 0x6b0 | x11 | x8
  unsigned long ***v86; // d0 | stack - 0x320 | stack - 0x338 | x23 | x24 | x26
  unsigned long ***v87; // q0 | stack - 0x318 | stack - 0x338 | stack - 0x5c8 | x9
  unsigned long ***v88; // d0 | stack - 0x310 | stack - 0x5c0 | x10
  unsigned long ***v89; // q0 | stack - 0x308
  unsigned long ***v90; // d0 | stack - 0x300
  unsigned long ***v91; // q0 | stack - 0x2f8
  unsigned long ***v92; // d0 | stack - 0x2f0
  unsigned long ***v93; // q0 | stack - 0x2e8
  unsigned long ***v94; // d0 | stack - 0x2e0
  unsigned long ***v95; // q0 | stack - 0x2d8
  unsigned long ***v96; // d0 | stack - 0x2d0
  unsigned long ***v97; // q0 | stack - 0x2c8
  unsigned long ***v98; // d0 | stack - 0x2c0
  unsigned long ***v99; // q0 | stack - 0x2b8
  unsigned long ***v100; // d0 | stack - 0x2b0
  unsigned long ***v101; // q0 | stack - 0x2a8
  unsigned long *****v102; // stack - 0x698 | stack - 0xb8 | x11 | x20 | x8
  unsigned long v103; // stack - 0x6a0 | stack - 0xb0 | x8
  long *v104; // stack - 0x3e8 | stack - 0xa0 | x20 | x8
  unsigned long v105; // stack - 0x3f0 | stack - 0x98 | x8 | x9
  long *v106; // stack - 0x6d0 | stack - 0x90 | x23
  long v107; // stack - 0x698 | stack - 0x80 | x0 | x21 | x8
  long v108; // stack - 0x6b8 | stack - 0x78 | x12 | x8
  
  v53 = 0;
  __RNvXs51_Cse8sEpx4w0MC_14delta_settingsNtB6_8SettingsNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,a0);
  v88 = v59;
  *(unsigned long ****)v84 = (unsigned long *****)v57;
  v57 = NULL;
  v59 = NULL;
  if (!*(unsigned long ****)v84)
    v88 = NULL;
  v21 = (unsigned long ****)CONCAT71(0,*(unsigned long ****)v84 != NULL);
  v83 = NULL;
  *(unsigned long *)&v84[8] = v58;
  *(unsigned long *)&v85[8] = 0;
  *(unsigned long *)v85 = (unsigned long)v21;
  v86 = (unsigned long ***)*(unsigned long ****)v84;
  v87 = v58;
  v89 = (unsigned long ***)0x2;
  v101 = (unsigned long ***)0x2;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCse8sEpx4w0MC_14delta_settings23LegacyModelRoleOverrideEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtNtNtB6_11collections5btree3map8IntoIterNtNtB6_6string6StringINtB3q_8BTreeMapB45_NtB13_23LegacyModelRoleSettingsEEINtNtB2w_10filter_map9FilterMapIB3o_B45_B4K_ENCNCNvMsb_B13_NtB13_24ModelPreferencesSettings26take_legacy_role_overrides00ENCB64_0EE9from_iterB13_(&v20,&v21);
  v51 = v65;
  v47 = v60;
  v65 = 0xffffffffffffffff;
  v60 = (unsigned long ***)0xffffffffffffffff;
  if (v47 != (unsigned long ***)0xffffffffffffffff) { // branch-flip
    v53 = v67;
    v54 = v51;
    v55 = v66;
    v80 = v64;
    memcpy(&v28,&v61,0x10);
    v78 = v62;
    v79 = v63;
  }
  else if ((unsigned long)(v51 - 1U) <= 0xfffffffffffffffd)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v51,1);
  v22 = NULL;
  v45 = &v69[v70 * 10];
  v103 = 0;
  v25 = v69;
  v104 = v69;
  v105 = v20;
  v106 = v45;
  if (v70) {
    v40 = v69;
label_104ab8fc0:
    v41 = &v40[10];
    v51 = *v40;
    v104 = v41;
    if (v51 != -1) {
      v30 = v69[1];
      v33 = (unsigned long ****)v69[3];
      v48 = (unsigned long ******)v69[6];
      v52 = (unsigned long *******)v69[7];
      if (v33 == (unsigned long ****)0xffffffffffffffff) {
label_104ab9208:
        if (v51)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v51,1);
        if ((unsigned long)((long)v48 - 1U) <= 0xfffffffffffffffd) goto label_104ab8fac;
        goto label_104ab8fb4;
      }
      v37 = v69[2];
      v36 = v69[8];
      v11 = *(unsigned char *)&v69[9];
      v44 = (unsigned long ***)v69[4];
      v7 = v69[5];
      if (2 <= v11) { // branch-flip
        v43 = "workerscouta mapa sequenceFromUtf8Errorbyteserrora Display implementation returned an error unexpectedlyError";
        if (v11 != 2)
          v43 = "reviewerthinkingProfilesagent.mdpersonalcheckoutskill.mdrequestsAdvancedTimelineStartingmoonshotDivergedNoAccessNotInSetNodeDown(";
        v42 = (unsigned long *****)0x6;
        if (v11 != 2)
          v42 = (unsigned long *****)0x8;
      }
      else {
        if (v11) {
          if (v33)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v33,1);
          goto label_104ab9208;
        }
        v43 = "scouta mapa sequenceFromUtf8Errorbyteserrora Display implementation returned an error unexpectedlyError";
        v42 = (unsigned long *****)0x5;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v31 = (unsigned long **)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v42,1);
      if (v31) {
        memcpy(v31,v43,(unsigned long)v42);
        *(unsigned long ******)v84 = v42;
        if (v22) {
          v56 = v102;
          v38 = v22;
          while( true ) {
            v12 = ((unsigned short *)v38)[0x451];
            v46 = (long)(unsigned long ***)(unsigned long)v12 * 0x18;
            v49 = (unsigned long ***)0xffffffffffffffff;
            v34 = &v38[0xf3];
            do {
              v17 = (unsigned long ***)(unsigned long)v12;
              v16 = v86;
              if (!v46) goto label_104ab9104;
              v2 = &v34[3];
              v8 = (unsigned long *****)v34[2];
              v4 = v42;
              if (v8 <= v42)
                v4 = v8;
              v29 = memcmp(v31,v34[1],(unsigned long)v4);
              v5 = (long)v42 - (long)v8;
              if (v29)
                v5 = v29;
              v1 = 0 < v5;
              if (v5 <= -1)
                v1 = '\xff';
              v49 = (unsigned long ***)((long)v49 + 1);
              v46 -= 0x18;
              v34 = v2;
            } while (v1 == '\x01');
            v17 = v49;
            v16 = v86;
            if (!v1) {
              *(unsigned long *)v84 = v56;
              *(unsigned long *)v85 = (unsigned long)&v22;
              v21 = (unsigned long *****)0xffffffffffffffff;
              v83 = (void *)v38;
              *(unsigned long ****)&v84[8] = v49;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v42,1);
              goto label_104ab914c;
            }
label_104ab9104:
            v86 = v17;
            if (!v56) goto label_104ab9230;
            v38 = (unsigned long **)v38[(long)v86 + 0x115];
            v56 = (unsigned long *****)((long)v56 - 1);
            v86 = v16;
          }
        }
        v83 = (void *)v31;
        *(unsigned long ****)&v84[8] = &v22;
        *(unsigned long *)&v14[8] = 0;
        *(unsigned long *)v14 = *(unsigned long *)&v85[8];
        *(unsigned __int128 *)v85 = *(unsigned __int128 *)v14 << 0x40;
        v21 = v42;
        goto label_104ab916c;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v42);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    goto label_104ab9254;
  }
label_104ab9254:
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCse8sEpx4w0MC_14delta_settings23LegacyModelRoleOverrideENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&v25);
  if (v47 == (unsigned long ***)0xffffffffffffffff) goto label_104ab944c;
  v72 = SUB168(*(unsigned __int128 *)v28,8);
  v71 = SUB168(*(unsigned __int128 *)v28,0);
  v73 = v79;
  v26 = v78;
  v23 = (unsigned long ****)v47;
  v74 = v80;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v31 = (unsigned long **)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1);
  if (!v31)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
  ((unsigned short *)v31)[2] = 0x7265;
  *(unsigned int *)v31 = 0x6b726f77;
  if (v22) {
    v38 = v22;
    v42 = v102;
    while( true ) {
      v12 = ((unsigned short *)v38)[0x451];
      v51 = (long)(unsigned long ***)(unsigned long)v12 * 0x18;
      v47 = (unsigned long ***)0xffffffffffffffff;
      v34 = &v38[0xf3];
      do {
        if (!v51) {
          v47 = (unsigned long ***)(unsigned long)v12;
          goto label_104ab932c;
        }
        v2 = &v34[3];
        v9 = v34[2];
        v30 = 6 - (long)v9;
        if ((unsigned long *)0x7 <= v9 || !v30)
          v9 = (unsigned long *)0x6;
        v29 = memcmp(v31,v34[1],(unsigned long)v9);
        if (v29)
          v30 = v29;
        v1 = 0 < v30;
        if (v30 <= -1)
          v1 = '\xff';
        v47 = (unsigned long ***)((long)v47 + 1);
        v51 -= 0x18;
        v34 = v2;
      } while (v1 == '\x01');
      if (!v1) {
        *(unsigned long *)v85 = (unsigned long)&v22;
        v21 = (unsigned long *****)0xffffffffffffffff;
        v83 = (void *)v38;
        *(unsigned long ******)v84 = v42;
        *(unsigned long ****)&v84[8] = v47;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,6,1);
        goto label_104ab9390;
      }
label_104ab932c:
      if (!v42) goto label_104ab98d4;
      v38 = (unsigned long **)v38[(long)v47 + 0x115];
      v42 = (unsigned long *****)((long)v42 - 1);
    }
  }
  v21 = (unsigned long *****)0x6;
  v83 = (void *)v31;
  *(unsigned long ****)&v84[8] = &v22;
  *(unsigned long *)v84 = (unsigned long *****)0x6;
  *(unsigned long *)&v15[8] = 0;
  *(unsigned long *)v15 = *(unsigned long *)&v85[8];
  *(unsigned __int128 *)v85 = *(unsigned __int128 *)v15 << 0x40;
label_104ab9390:
  v51 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10or_defaultCse8sEpx4w0MC_14delta_settings(&v21);
  v21 = &v23;
  v83 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  *(unsigned long *)&v84[8] = (unsigned long ***)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  *(unsigned long *)v84 = (unsigned long *****)&v26;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v25,0x1093626f7,&v21);
  v30 = *(long *)*(char (*)[16])(v51 + 0x60);
  if (1 <= v30)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v51 + 0x68),v30,1);
  *(unsigned long *)&v13[8] = (unsigned long)v104;
  *(unsigned long *)v13 = (unsigned long)v25;
  *(char (*)[16])(v51 + 0x60) = *(unsigned __int128 *)v13;
  *(unsigned long *)(v51 + 0x70) = v105;
  if (1 <= *(long *)(v51 + 0x78))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v51 + 0x80),*(long *)(v51 + 0x78),1);
  *(long *)(v51 + 0x78) = v54;
  *(unsigned long *)(v51 + 0x80) = v55;
  *(unsigned long *)(v51 + 0x88) = v53;
  if (v23)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v23,1);
  if (v26)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v26,1);
label_104ab944c:
  v32 = v103;
  v31 = v22;
  v72 = *a1;
  v26 = (unsigned long *****)a1[1];
  v77 = a1[2];
  if (!v72)
    v77 = 0;
  v23 = (unsigned long ***)(unsigned long)(v72 != NULL);
  v71 = 0;
  v74 = NULL;
  v73 = (unsigned long *******)v23;
  v75 = v72;
  v76 = (unsigned long *****)v26;
label_104ab94cc:
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10dying_nextCse8sEpx4w0MC_14delta_settings(&v21,&v23);
  if (v21) {
    v47 = (unsigned long ***)v21[(long)*(unsigned long *)v84 * 3 + 0xf3];
    if (v47 != (unsigned long ***)0xffffffffffffffff) {
      v44 = (unsigned long ***)v21[(long)*(unsigned long *)v84 * 3 + 0xf4];
      v48 = (unsigned long ******)v21[(long)*(unsigned long *)v84 * 3 + 0xf5];
      v33 = (unsigned long ****)&v21[(long)*(unsigned long *)v84 * 0x16];
      v94 = v33[0xe];
      v95 = v33[0xf];
      v96 = v33[0x10];
      v97 = v33[0x11];
      v98 = v33[0x12];
      v99 = v33[0x13];
      v100 = v33[0x14];
      v101 = v33[0x15];
      v86 = v33[6];
      v87 = v33[7];
      v88 = v33[8];
      v89 = v33[9];
      v90 = v33[10];
      v91 = v33[0xb];
      v92 = v33[0xc];
      v93 = v33[0xd];
      v21 = (unsigned long ****)*v33;
      v83 = (unsigned long ***)v33[1];
      *(unsigned __int128 *)v84 = *(char (*)[16])&v33[2];
      *(unsigned __int128 *)v85 = *(char (*)[16])&v33[4];
      if (v27) {
        v50 = v68;
        v52 = v27;
        while( true ) {
          v12 = ((unsigned short *)v52)[0x451];
          v51 = (long)(unsigned long *******)(unsigned long)v12 * 0x18;
          v39 = (unsigned long *******)0xffffffffffffffff;
          v35 = &v52[0xf3];
          do {
            v18 = (unsigned long *******)(unsigned long)v12;
            v3 = v82;
            if (!v51) goto label_104ab95dc;
            v3 = &v35[3];
            v10 = v35[2];
            v6 = v48;
            if (v10 <= v48)
              v6 = v10;
            v29 = memcmp(v44,v35[1],(unsigned long)v6);
            v30 = (long)v48 - (long)v10;
            if (v29)
              v30 = v29;
            v1 = 0 < v30;
            if (v30 <= -1)
              v1 = '\xff';
            v39 = (unsigned long *******)((long)v39 + 1);
            v51 -= 0x18;
            v35 = v3;
          } while (v1 == '\x01');
          v18 = v39;
          v3 = v82;
          if (!v1) {
            *(unsigned long *)&v28[8] = (unsigned long)v52;
            *(unsigned long *)v28 = 0xffffffffffffffff;
            v78 = v50;
            v79 = v39;
            v80 = (unsigned long *******)&v27;
            if (v47)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v47,1);
            goto label_104ab94c0;
          }
label_104ab95dc:
          v82 = v18;
          if (!v50) goto label_104ab9624;
          v52 = (unsigned long *******)v52[(long)v82 + 0x115];
          v50 = (unsigned long ******)((long)v50 + -1);
          v82 = v3;
        }
      }
      *(unsigned long *)&v28[8] = (unsigned long)v44;
      *(unsigned long *)v28 = (unsigned long)v47;
      v80 = NULL;
      v78 = v48;
      v79 = (unsigned long *******)&v27;
      goto label_104ab94c0;
    }
  }
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&v23);
  if (!v31)
    v32 = 0;
  v23 = (unsigned long ****)(unsigned long)(v31 != NULL);
  v71 = 0;
  v72 = v31;
  v26 = (unsigned long ******)v102;
  v74 = NULL;
  v75 = v31;
  v76 = v102;
  v73 = (unsigned long *******)v23;
  v77 = v32;
label_104ab96b0:
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10dying_nextCse8sEpx4w0MC_14delta_settings(&v21,&v23);
  if (v21) {
    v47 = (unsigned long ***)v21[(long)*(unsigned long *)v84 * 3 + 0xf3];
    if (v47 != (unsigned long ***)0xffffffffffffffff) {
      v44 = (unsigned long ***)v21[(long)*(unsigned long *)v84 * 3 + 0xf4];
      v48 = (unsigned long ******)v21[(long)*(unsigned long *)v84 * 3 + 0xf5];
      v33 = (unsigned long ****)&v21[(long)*(unsigned long *)v84 * 0x16];
      v94 = v33[0xe];
      v95 = v33[0xf];
      v96 = v33[0x10];
      v97 = v33[0x11];
      v98 = v33[0x12];
      v99 = v33[0x13];
      v100 = v33[0x14];
      v101 = v33[0x15];
      v86 = v33[6];
      v87 = v33[7];
      v88 = v33[8];
      v89 = v33[9];
      v90 = v33[10];
      v91 = v33[0xb];
      v92 = v33[0xc];
      v93 = v33[0xd];
      v21 = (unsigned long ****)*v33;
      v83 = (unsigned long ***)v33[1];
      *(unsigned __int128 *)v84 = *(char (*)[16])&v33[2];
      *(unsigned __int128 *)v85 = *(char (*)[16])&v33[4];
      if (v27) {
        v52 = v27;
        v50 = v68;
        while( true ) {
          v12 = ((unsigned short *)v52)[0x451];
          v51 = (long)(unsigned long *******)(unsigned long)v12 * 0x18;
          v39 = (unsigned long *******)0xffffffffffffffff;
          v35 = &v52[0xf3];
          do {
            v18 = (unsigned long *******)(unsigned long)v12;
            v3 = v82;
            if (!v51) goto label_104ab97c0;
            v3 = &v35[3];
            v10 = v35[2];
            v6 = v48;
            if (v10 <= v48)
              v6 = v10;
            v29 = memcmp(v44,v35[1],(unsigned long)v6);
            v30 = (long)v48 - (long)v10;
            if (v29)
              v30 = v29;
            v1 = 0 < v30;
            if (v30 <= -1)
              v1 = '\xff';
            v39 = (unsigned long *******)((long)v39 + 1);
            v51 -= 0x18;
            v35 = v3;
          } while (v1 == '\x01');
          v18 = v39;
          v3 = v82;
          if (!v1) {
            *(unsigned long *)&v28[8] = (unsigned long)v52;
            *(unsigned long *)v28 = 0xffffffffffffffff;
            v78 = v50;
            v79 = v39;
            v80 = (unsigned long *******)&v27;
            if (v47)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v47,1);
            goto label_104ab96a4;
          }
label_104ab97c0:
          v82 = v18;
          if (!v50) goto label_104ab9808;
          v52 = (unsigned long *******)v52[(long)v82 + 0x115];
          v50 = (unsigned long ******)((long)v50 + -1);
          v82 = v3;
        }
      }
      *(unsigned long *)&v28[8] = (unsigned long)v44;
      *(unsigned long *)v28 = (unsigned long)v47;
      v80 = NULL;
      v78 = v48;
      v79 = (unsigned long *******)&v27;
      goto label_104ab96a4;
    }
  }
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&v23);
  __RNvCshTRkAf01xzq_14agent_profiles25validate_profile_settings(&v23,&v27);
  if (v23 != (unsigned long ****)0xffffffffffffffff) {
    *(unsigned long *)&v84[8] = (unsigned long ***)v26;
    *(unsigned long *)v84 = (unsigned long *****)v72;
    v21 = (unsigned long *****)v23;
    v83 = (void *)v71;
    *(unsigned long *)&v85[8] = (unsigned long)v74;
    *(unsigned long *)v85 = (unsigned long)v73;
    v86 = (unsigned long ***)v75;
    v32 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorE4fromCse8sEpx4w0MC_14delta_settings(&v21);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings8SettingsEBD_(v19);
    return v32;
  }
  memcpy(&v21,v19,0x290);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings8SettingsEBD_(a0);
  memcpy(a0,&v21,0x290);
  return 0;
label_104ab9230:
  *(unsigned long *)&v85[8] = 0;
  *(unsigned long *)v85 = (unsigned long)v38;
  v83 = (void *)v31;
  *(unsigned long ****)&v84[8] = &v22;
  v21 = v42;
label_104ab914c:
label_104ab916c:
  v46 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10or_defaultCse8sEpx4w0MC_14delta_settings(&v21);
  *(unsigned long *)&v84[8] = (unsigned long ***)v48;
  *(unsigned long *)v84 = (unsigned long *****)v7;
  *(unsigned long *)&v85[8] = v36;
  *(unsigned long *)v85 = (unsigned long)v52;
  v21 = (unsigned long *****)v33;
  v83 = (void *)v44;
  v24 = v51;
  v107 = v30;
  v108 = v37;
  __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsE6insertCse8sEpx4w0MC_14delta_settings(&v23,v46 + 0x90,&v24,&v21);
  if (v23 != (unsigned long ****)0xffffffffffffffff) {
    if (v23)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v23,1);
    if (1 <= (long)v26) {
      v52 = v73;
      v48 = v26;
label_104ab8fac:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v48,1);
    }
  }
label_104ab8fb4:
  v69 = v41;
  v40 = v41;
  if (v41 == v45) goto label_104ab9254;
  goto label_104ab8fc0;
label_104ab98d4:
  *(unsigned long *)&v85[8] = 0;
  *(unsigned long *)v85 = (unsigned long)v38;
  v21 = (unsigned long *****)0x6;
  v83 = (void *)v31;
  *(unsigned long ****)&v84[8] = &v22;
  *(unsigned long *)v84 = (unsigned long *****)0x6;
  v86 = v47;
  goto label_104ab9390;
label_104ab9624:
  v81 = 0;
  *(unsigned long *)&v28[8] = (unsigned long)v44;
  *(unsigned long *)v28 = (unsigned long)v47;
  v78 = v48;
  v79 = (unsigned long *******)&v27;
  v80 = v52;
label_104ab94c0:
  __RNvMs2_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE9or_insertCse8sEpx4w0MC_14delta_settings(v28,&v21);
  goto label_104ab94cc;
label_104ab9808:
  v81 = 0;
  *(unsigned long *)&v28[8] = (unsigned long)v44;
  *(unsigned long *)v28 = (unsigned long)v47;
  v78 = v48;
  v79 = (unsigned long *******)&v27;
  v80 = v52;
label_104ab96a4:
  __RNvMs2_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE9or_insertCse8sEpx4w0MC_14delta_settings(v28,&v21);
  goto label_104ab96b0;
}
