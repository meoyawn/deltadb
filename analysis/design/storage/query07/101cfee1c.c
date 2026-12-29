// Generated c pseudocode; not original source.
// Address: 0x101cfee1c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB6_18StorageTransaction13reclaim_spaceNCNCNCNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB1s_9Workspace32run_thread_storage_janitor_slice000EB1u_(char *a0,long *a1,unsigned long a2,unsigned long a3,unsigned int *a4) // return-dupe x4
{
  unsigned int *v1; // x13 | x14
  unsigned int v2; // w28 | w8
  unsigned int v3; // stack - 0x10f | w28
  char v4; // w19
  unsigned long v5; // x19 | x24 | x8
  char v6 [16]; // d0 | q0 | stack - 0x1e8 | stack - 0x1f0 | x1:x0
  int v7; // stack - 0xd0
  char v8 [16]; // q0 | stack - 0x150 | stack - 0x178 | stack - 0xab | stack - 0xb0 | x1
  char v9 [16]; // q1 | stack - 0x140 | stack - 0x168 | stack - 0x9b | stack - 0xa0 | stack - 0xa3 | stack - 0xa8 | x1 | x2
  char v10 [5]; // stack - 0xc8
  char v11 [5]; // stack - 0xc8
  undefined3 v12; // stack - 0xc3
  undefined3 v13; // stack - 0xc3
  int v14; // stack - 0x118 | w8 | w9
  int v15; // stack - 0x118 | stack - 0xd0 | w8 | w9
  unsigned long v16; // stack - 0x1a8 | x19 | x8
  long *v17; // stack - 0x120 | x0 | x8
  long v18; // stack - 0x190 | x24 | x8
  long *v19; // d0 | stack - 0x1e0 | x8
  char v20 [16]; // q1 | stack - 0x1d0 | x8
  long v21; // stack - 0x188 | x1 | x8
  bool v22; // tmpzr | w19 | w22 | zr
  unsigned int *v23; // stack - 0x1a0 | x0 | x20 | x24 | x8
  unsigned long v24; // stack - 0x100 | x0 | x19
  long *v25; // x25 | x8
  unsigned long v26; // stack - 0x210 | x0 | x10 | x23 | x28 | x8 | x9
  unsigned int *v27; // stack - 0x1f8 | x23 | x8 | x9
  unsigned int *v28; // x0 | x10 | x11 | x27
  unsigned long v29; // d0 | d1 | d8 | ram 0x106fee010 | stack - 0x1f0 | x11
  unsigned int *v30; // x11
  unsigned int *v31; // tmp_ldxn | x13 | x14 | x9
  unsigned long v32; // stack - 0x198 | stack - 0x1a8 | x19 | x21 | x23 | x8
  long *v33; // x20
  unsigned long v34; // stack - 0x198 | x0 | x19 | x21 | x23
  long v35; // tmp_ldxn | x22 | x8
  unsigned long v36; // x12 | x24
  long *v37; // x25
  long *v38; // x1 | x26
  unsigned long v39; // q0 | q1 | stack - 0x1e8 | x0 | x27
  long v40; // d0 | stack - 0x190 | tmp_ldxn | x2 | x20 | x24 | x8
  unsigned long v41; // d3 | x20
  unsigned long v42; // q3
  unsigned long v43; // d5
  unsigned long v44; // q5
  unsigned long v45; // d7
  unsigned long v46; // q7
  unsigned __int128 v47; // x1:x0
  char v48 [12]; // w1:x0
  unsigned long v49; // q0 | stack - 0x1d8
  char v50 [16]; // q0 | stack - 0x1c0 | w8 | x8
  unsigned int *v51; // stack - 0x1a0 | x0 | x20 | x24 | x8
  unsigned long v52; // stack - 0x198 | x21 | x23
  unsigned long v53; // stack - 0x180 | x0
  int v54; // stack - 0x158 | w8
  unsigned int v55; // stack - 0x114 | w9
  unsigned char v56; // stack - 0x110 | w19
  unsigned int v57; // stack - 0x10f
  undefined3 v58; // stack - 0x10b
  undefined5 v59; // stack - 0x108
  undefined3 v60; // stack - 0x103
  undefined5 v61; // stack - 0x100
  undefined3 v62; // stack - 0xfb
  undefined5 v63; // stack - 0xf8
  undefined3 v64; // stack - 0xf3
  undefined5 v65; // stack - 0xf0
  undefined3 v66; // stack - 0xeb
  undefined5 v67; // stack - 0xe8
  undefined3 v68; // stack - 0xe3
  undefined5 v69; // stack - 0xe0
  undefined3 v70; // stack - 0xdb
  unsigned int v71; // stack - 0xd8
  unsigned int v72; // stack - 0xd4 | w10
  unsigned int v73; // stack - 0x10f | stack - 0x114 | stack - 0xcc | w9
  char v74 [5]; // stack - 0x10f | stack - 0x110 | stack - 0xc8
  undefined3 v75; // stack - 0x10b | stack - 0xc3
  undefined5 v76; // stack - 0x108 | stack - 0xc0
  undefined3 v77; // stack - 0x103 | stack - 0xbb
  undefined5 v78; // stack - 0x100 | stack - 0xb8
  undefined3 v79; // stack - 0xb3 | stack - 0xfb
  undefined5 v80; // stack - 0xb0 | stack - 0xf8
  undefined3 v81; // stack - 0xab | stack - 0xf3
  undefined5 v82; // stack - 0xa8 | stack - 0xf0
  undefined3 v83; // stack - 0xa3 | stack - 0xeb
  undefined5 v84; // stack - 0xa0 | stack - 0xe8
  undefined3 v85; // stack - 0x9b | stack - 0xe3
  undefined5 v86; // stack - 0x98 | stack - 0xe0
  undefined3 v87; // stack - 0x93 | stack - 0xdb
  unsigned int v88; // stack - 0x90 | stack - 0xd8
  unsigned int v89; // stack - 0x8c | stack - 0xd4 | w10
  
  v35 = *a1;
  (**(void **)(*(long *)(v35 + 0x38) + 0x218))(&v14,*(unsigned long *)(v35 + 0x30));
  v12 = v75;
  memcpy(&v10,&v74,5);
  v3 = v57;
  v7 = CONCAT13(v56,SUB43(v55,1));
  v29 = CONCAT44(v57,v7);
  v39 = CONCAT53(v59,v58);
  if (v14 != -1) { // branch-flip
    v78 = v61;
    v77 = v60;
    v80 = v63;
    v79 = v62;
    v82 = v65;
    v81 = v64;
    v84 = v67;
    v83 = v66;
    v86 = v69;
    v85 = v68;
    v88 = v71;
    v87 = v70;
    v89 = v72;
    v76 = v59;
    v75 = v58;
    v74._0_5_ = SUB85((unsigned long)v29 >> 0x18,0);
    v15 = v14;
    v73 = v55;
    *(unsigned long *)&a0[8] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCsf6Ugp14WWaS_9delta_app(&v15);
  }
  else {
    v74._0_5_ = SUB85(v39,0);
    memcpy(&v11,&v74,5);
    v75 = (undefined3)((undefined5)v59 >> 0x10);
    v13 = v75;
    if (!(v55 & 1)) {
      v19 = *(long **)a4;
      v49 = *(unsigned long *)&a4[2];
      *(unsigned __int128 *)v20 = *(char (*)[16])&a4[4];
      *(unsigned __int128 *)v50 = *(char (*)[16])&a4[8];
      memcpy(&v74,&v10,5); // branch-flip
      v75 = v12;
      if (a3) {
        (**(void **)(*(long *)(v35 + 0x38) + 0x150))(&v14,*(unsigned long *)(v35 + 0x30),a3);
        if (v14 != -1) {
          v74._0_5_ = (undefined5)CONCAT41(v57,v56);
          v83 = v66;
          v82 = v65;
          v81 = v64;
          v80 = v63;
          v87 = v70;
          v86 = v69;
          v85 = v68;
          v84 = v67;
          v89 = v72;
          v88 = v71;
          v15 = v14;
          v73 = v55;
          v77 = v60;
          v76 = v59;
          v75 = v58;
          v79 = v62;
          v78 = v61;
          v26 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCsf6Ugp14WWaS_9delta_app(&v15);
          v22 = 1;
          goto label_101cff57c;
        }
        v32 = CONCAT35(v62,v61);
        if (v62 >> 0x13) {
          v38 = NULL;
label_101cfef60:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v38,v32 << 4);
          goto label_101cfef6c;
        }
        v40 = CONCAT35(v58,CONCAT41(v57,v56));
        a4 = (unsigned int *)CONCAT35(v60,v59);
        if (v32) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v38 = (long *)0x8;
          v23 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v32 << 4,8);
          if (!v23) goto label_101cfef60;
          v26 = v32 * 8 - 8;
          if ((0x48 <= v26) && ((&a4[v32 * 2] <= v23 || (&v23[v32 * 4] <= a4)))) {
            v26 = (v26 >> 3) + 1;
            v34 = v26 & 0x3ffffffffffffff8;
            v27 = &a4[v34 * 2];
            v36 = v26 & 0x3ffffffffffffff8;
            v28 = &a4[8];
            v31 = &v23[0x10];
            do {
              v41 = *(unsigned long *)&v28[-8];
              v42 = *(unsigned long *)&v28[-6];
              v43 = *(unsigned long *)&v28[-4];
              v44 = *(unsigned long *)&v28[-2];
              v30 = &v28[0x10];
              v45 = *(unsigned long *)v28;
              v46 = *(unsigned long *)&v28[2];
              v29 = *(unsigned long *)&v28[4];
              v39 = *(unsigned long *)&v28[6];
              v31[-0x10] = 0;
              v31[-0xf] = 0;
              *(unsigned long *)&v31[-0xe] = v41;
              v31[-0xc] = 0;
              v31[-0xb] = 0;
              *(unsigned long *)&v31[-10] = v42;
              v31[-8] = 0;
              v31[-7] = 0;
              *(unsigned long *)&v31[-6] = v43;
              v31[-4] = 0;
              v31[-3] = 0;
              *(unsigned long *)&v31[-2] = v44;
              v1 = &v31[0x20];
              v31[0] = 0;
              v31[1] = 0;
              *(unsigned long *)&v31[2] = v45;
              v31[4] = 0;
              v31[5] = 0;
              *(unsigned long *)&v31[6] = v46;
              v31[8] = 0;
              v31[9] = 0;
              *(unsigned long *)&v31[10] = v29;
              v31[0xc] = 0;
              v31[0xd] = 0;
              *(unsigned long *)&v31[0xe] = v39;
              v36 -= 8;
              v28 = v30;
              v31 = v1;
            } while (v36);
            if (v26 == v34) goto label_101cff104;
          }
          else {
            v34 = 0;
            v27 = a4;
          }
          v28 = &v23[v34 * 4 + 2];
          do {
            v31 = &v27[2];
            v29 = *(unsigned long *)v27;
            v28[-2] = 0;
            v28[-1] = 0;
            *(unsigned long *)v28 = v29;
            v34 += 1;
            v28 = &v28[4];
            v27 = v31;
          } while (v31 != &a4[v32 * 2]);
        }
        else {
          v34 = 0;
          v23 = (unsigned int *)0x8;
        }
label_101cff104:
        if (v40)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a4,v40 << 3,8);
        v29 = dat_106fee010;
        v26 = 0;
        v16 = v32;
        v51 = v23;
        v52 = v34;
label_101cff134:
        v32 = v52;
        if (v52) {
label_101cff23c:
          v52 = 0;
          v27 = &v51[v32 * 4];
          v34 = v26 + 1;
          v26 = v34 + (v32 * 0x10 - 0x10 >> 4);
          v23 = v51;
          do {
            v3 = *v23;
            v40 = *(long *)&v23[2];
            v18 = v40;
            (**(void **)(*(long *)(v35 + 0x38) + 0x118))(&v15,*(unsigned long *)(v35 + 0x30),v40);
            if (v15 != -1) {
              v26 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCsf6Ugp14WWaS_9delta_app(&v15);
label_101cff700:
              v22 = 1;
label_101cff714:
              if (v16)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v16 << 4,8);
              goto label_101cff57c;
            }
            v21 = CONCAT35(v75,v74._0_5_);
            v53 = CONCAT35(v77,v76);
            memcpy(&v8[8],&v80,5);
            *(unsigned long *)v8 = CONCAT35(v79,v78);
            memcpy(&v8[0xd],&v81,3);
            memcpy(&v9[5],&v83,3);
            memcpy(&v9,&v82,5);
            memcpy(&v9[8],&v84,5);
            memcpy(&v9[0xd],&v85,3);
            if (v21 == -1) {
              v73 = (unsigned long)&v18 >> 0x20;
              v15 = (int)&v18;
              v75 = 0;
              v74._0_5_ = 0x1062fd594;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v14,0x10938488d,&v15);
              __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v15);
              v26 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECsf6Ugp14WWaS_9delta_app(&v14,&v15);
              goto label_101cff700;
            }
            v54 = (int)v86;
            v2 = v3;
            if (!v54)
              v2 = 1;
            if (v2 != 1) {
              v73 = (unsigned long)&v18 >> 0x20;
              v15 = (int)&v18;
              v75 = 0;
              v74._0_5_ = 0x1062fd594;
              v26 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10934ec3a,&v15);
label_101cffa8c:
              v22 = 1;
label_101cffaa0:
              if (v21)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v21,1);
              if (*(unsigned long *)&v8[8])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,*(unsigned long *)&v8[8],1);
              goto label_101cff714;
            }
            *(unsigned __int128 *)v6 = __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB2_19PersistenceRegistry17node_type_by_name(v53,CONCAT35(v79,v78));
            if (!(SUB168(*(unsigned __int128 *)v6,0) & 1)) {
              v73 = (unsigned long)&v18 >> 0x20;
              v15 = (int)&v18;
              v75 = 0;
              v74._0_5_ = 0x1062fd594;
              v77 = (undefined3)((unsigned long)&v21 >> 0x28);
              v76 = SUB85(&v21,0);
              v79 = 0;
              v78 = 0x101e5cf88;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v14,0x109384834,&v15);
              __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v15);
              v26 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECsf6Ugp14WWaS_9delta_app(&v14,&v15);
              goto label_101cffa8c;
            }
            if (*(long *)(v35 + 0x20)) {
              __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095f0ae8);
label_101cff8b0:
              v73 = (unsigned long)&v18 >> 0x20;
              v15 = (int)&v18;
              v75 = 0;
              v74._0_5_ = 0x1062fd594;
              v34 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10934ebf6,&v15);
label_101cff8d0:
              *v38 = *v38 + 1;
label_101cff8e0:
              v22 = 1;
label_101cff514:
              v35 = *v17;
              *v17 = v35 + -1;
              LORelease();
              if (v35 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v17);
              }
              v26 = v34;
              goto label_101cffaa0;
            }
            *(unsigned long *)(v35 + 0x20) = 0xffffffffffffffff;
            v39 = *(unsigned long *)(v35 + 0x28);
            v17 = (long *)__RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState28create_node_handle_with_type(v39,v18,SUB168(*(unsigned __int128 *)v6,8));
            *(long *)(v35 + 0x20) = *(long *)(v35 + 0x20) + 1;
            v47 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle10borrow_mut(&v17,v35);
            v38 = SUB168(v47,8);
            v28 = SUB168(v47,0);
            if (v3 & 1) { // branch-flip
              if ((!(*v28 & 1)) || (v28[1])) goto label_101cff8b0;
              if (*(long *)(v35 + 0xe8)) {
                __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095f0aa0);
label_101cffab4:
                __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095f0ad0);
                goto label_101cffac0;
              }
              *(unsigned long *)(v35 + 0xe8) = 0xffffffffffffffff;
              __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIduEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_uE0ECsf6Ugp14WWaS_9delta_app(v35 + 0xf0,v18 * 0x517cc1b727220a95,&v18);
              *(long *)(v35 + 0xe8) = *(long *)(v35 + 0xe8) + 1;
              if (!*(long *)&v28[4]) goto label_101cff3a0;
label_101cff3ec:
              *v38 = *v38 + 1;
            }
            else {
              *(unsigned long *)v28 = v29;
              if (*(long *)&v28[4]) goto label_101cff3ec;
label_101cff3a0:
              v24 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle15load_from_bytes(v28,*(unsigned long *)v9,*(unsigned long *)&v9[8]);
              if (v24) {
                v73 = (unsigned long)&v18 >> 0x20;
                v15 = (int)&v18;
                v75 = 0;
                v74._0_5_ = 0x1062fd594;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v14,0x109384862,&v15);
                v62 = (undefined3)(v24 >> 0x28);
                v61 = (undefined5)v24;
                v73 = 0xffffffff;
                v15 = -1;
                v34 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsf6Ugp14WWaS_9delta_app(&v14,&v15);
                goto label_101cff8d0;
              }
              *v38 = *v38 + 1;
              if (*(long *)(v35 + 0x20)) goto label_101cffab4;
              *(unsigned long *)(v35 + 0x20) = 0xffffffffffffffff;
              __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState12clock_insert(*(unsigned long *)(v35 + 0x28),&v17);
              *(long *)(v35 + 0x20) = *(long *)(v35 + 0x20) + 1;
            }
            v47 = __RNvMs9_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_13ArcNodeHandle10borrow_mut(&v17,v35);
            v38 = SUB168(v47,8);
            if (*(long *)(v35 + 0x20)) {
              __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095f0ab8);
              v26 = v3;
              goto label_101cff8f8;
            }
            *(unsigned long *)(v35 + 0x20) = 0xffffffffffffffff;
            __RNvMsl_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB5_12StorageState11remove_node(*(unsigned long *)(v35 + 0x28),SUB168(v47,0));
            *(long *)(v35 + 0x20) = *(long *)(v35 + 0x20) + 1;
            v4 = *(char *)(v35 + 0x138);
            *(char *)(v35 + 0x138) = 1;
            __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle6unload(SUB168(v47,0));
            *(char *)(v35 + 0x138) = v4;
            *v38 = *v38 + 1;
            if (!(v3 & 1)) {
              (**(void **)(*(long *)(v35 + 0x38) + 0x168))(&v14,*(unsigned long *)(v35 + 0x30),v40,*(unsigned long *)(v35 + 0x110),SUB168(*(unsigned __int128 *)v6,8));
              if (v14 != -1) {
                v81 = v64;
                v80 = v63;
                v83 = v66;
                v82 = v65;
                v85 = v68;
                v84 = v67;
                v87 = v70;
                v86 = v69;
                v89 = v72;
                v88 = v71;
                v75 = v58;
                *(unsigned int *)&v74[1] = v57;
                v74[0] = v56;
                v73 = v55;
                v15 = v14;
                v79 = v62;
                v78 = v61;
                v77 = v60;
                v76 = v59;
                v34 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCsf6Ugp14WWaS_9delta_app(&v15);
                goto label_101cff8e0;
              }
              v25 = (long *)(*(long *)(v35 + 0x118) + 0x58);
              *v25 = *v25 + 1;
            }
            v48 = __RNvMs_NtCsknDSj2gI8Pz_4gpui8executorNtB4_18BackgroundExecutor3now(&v19);
            if (SUB128(v48,0) != *(unsigned long *)v50) { // branch-flip
              if ((long)*(unsigned long *)v50 <= SUB128(v48,0)) {
label_101cff510:
                v22 = 0;
                goto label_101cff514;
              }
            }
            else if (SUB124(v48,8) >= (unsigned int)*(unsigned int *)&v50[8]) goto label_101cff510;
            v40 = *v17;
            *v17 = v40 + -1;
            LORelease();
            if (v40 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10NodeHandleEE9drop_slowB1n_(&v17);
            }
            if (v21)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v21,1);
            if (*(unsigned long *)&v8[8])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,*(unsigned long *)&v8[8],1);
            v34 += 1;
            v23 = &v23[4];
          } while (v23 != v27);
          if (v26 >= a3) goto label_101cff8f8;
          goto label_101cff134;
        }
        v32 = *(unsigned long *)(v35 + 0xe8);
        if (0x7fffffffffffffff <= v32) {
          __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a88); // return-dupe
          __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a28); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *(unsigned long *)(v35 + 0xe8) = v32 + 1;
        v34 = a3 - v26;
        if (v34) {
          v32 = 0;
          v33 = *(long **)(v35 + 0xf0);
          v40 = *v33;
          v36 = *(unsigned long *)(v35 + 0x108);
          v38 = (long *)(CONCAT17(-(0 <= v40),CONCAT16(-('\0' <= (char)((unsigned long)v40 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v40 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v40 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v40 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v40 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v40 >> 8)),-('\0' <= (char)v40)))))))) & 0x8080808080808080);
          v25 = &v33[1];
          do {
            if (!v36) {
              *(long *)(v35 + 0xe8) = *(long *)(v35 + 0xe8) + -1;
              if (v32) goto label_101cff23c;
              goto label_101cff8f8;
            }
            while (!v38) {
              v37 = &v25[1];
              v40 = *v25;
              v33 = &v33[-8];
              v38 = (long *)(CONCAT17(-(0 <= v40),CONCAT16(-('\0' <= (char)((unsigned long)v40 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v40 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v40 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v40 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v40 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v40 >> 8)),-('\0' <= (char)v40)))))))) & 0x8080808080808080);
              v25 = v37;
            }
            v34 -= 1;
            v5 = ((unsigned long)v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | ((unsigned long)v38 >> 7 & 0xff00ff00ff00ff) << 8;
            v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
            v36 -= 1;
            v39 = *(unsigned long *)((long)v33 + (0xfffffffffffffff8 - (LZCOUNT(v5 >> 0x20 | v5 << 0x20) & 0x78U)));
            if (v32 == v16) {
              v5 = v34;
              if (v36 <= v34)
                v5 = v36;
              v40 = 1;
              if (v34)
                v40 = v5 + 1;
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&v16,v32,v40,8,0x10);
            }
            v38 = (long *)((long)v38 - 1U & (unsigned long)v38);
            v23 = &v51[v32 * 4];
            v23[0] = 1;
            v23[1] = 0;
            *(unsigned long *)&v23[2] = v39;
            v32 += 1;
            v52 = v32;
          } while (v34);
          *(long *)(v35 + 0xe8) = *(long *)(v35 + 0xe8) + -1;
          goto label_101cff23c;
        }
        *(unsigned long *)(v35 + 0xe8) = v32;
label_101cff8f8:
        if (v16)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v16 << 4,8);
        v35 = *v19;
        *v19 = v35 + -1;
        LORelease();
        if (v35 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&v19);
        }
        v35 = *(long *)*(unsigned long *)v20;
        *(long *)*(unsigned long *)v20 = v35 + -1;
        LORelease();
        if (v35 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1z_3app3AppEEp6OutputINtNtBR_6option6OptionINtNtBR_6result6ResultIBx_NtNtB1z_6assets11RenderImageENtNtNtB1z_8elements3img15ImageCacheErrorEEEL_E9drop_slowB1z_(v20);
        }
      }
      else {
        v26 = 0;
        v22 = 0;
label_101cff57c:
        v35 = *v19;
        *v19 = v35 + -1;
        LORelease();
        if (v35 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(&v19);
        }
        v35 = *(long *)*(unsigned long *)v20;
        *(long *)*(unsigned long *)v20 = v35 + -1;
        LORelease();
        if (v35 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1z_3app3AppEEp6OutputINtNtBR_6option6OptionINtNtBR_6result6ResultIBx_NtNtB1z_6assets11RenderImageENtNtNtB1z_8elements3img15ImageCacheErrorEEEL_E9drop_slowB1z_(v20);
        }
        if (v22) {
          *(unsigned long *)&a0[8] = v26;
          goto label_101cff5c4;
        }
      }
      if (!v26) {
        *a0 = 0;
        return;
      }
      v35 = *a1;
      if (0x7fffffffffffffff <= *(unsigned long *)(v35 + 0xe8)) {
label_101cffac0:
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a40);
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a88);
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a28);
      }
      if (*(long *)(v35 + 0x108)) // branch-flip
        v22 = 1;
      else {
        (**(void **)(*(long *)(v35 + 0x38) + 0x150))(&v14,*(unsigned long *)(v35 + 0x30),1);
        if (v14 != -1) {
          v83 = v66;
          v82 = v65;
          v87 = v70;
          v86 = v69;
          v89 = v72;
          v88 = v71;
          v77 = v60;
          v76 = v59;
          v79 = v62;
          v78 = v61;
          v15 = v14;
          v73 = v55;
          *(unsigned long *)&a0[8] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCsf6Ugp14WWaS_9delta_app(&v15);
label_101cff5c4:
          *a0 = 0xff;
          return;
        }
        v35 = CONCAT35(v58,CONCAT41(v57,v56));
        v22 = CONCAT35(v62,v61) != 0;
        if (v35)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v60,v59),v35 << 3,8);
      }
      *a0 = 2;
      a0[1] = v22;
      *(unsigned long *)&a0[8] = v26;
      return;
    }
    v73 = v57;
    v15 = v7;
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsf6Ugp14WWaS_9delta_app(&a1[1],&v15);
    v15 = v7;
    v73 = v3;
    memcpy(&v74,&v11,5);
    v75 = v13;
    __RNvNtCs3D23YHuNlAj_7deltadb7history21reclaim_history_batch(&v14,a1,&v15,a2);
    v32 = v56;
    if (v56 != 2) {
label_101cfef6c:
      v41 = CONCAT44(v55,v14);
      v22 = 1;
      if (v32 & 1) { // branch-flip
        v73 = v3;
        v15 = v7;
        memcpy(&v74,&v11,5);
        v75 = v13;
        (**(void **)(*(long *)(*a1 + 0x38) + 0x220))(&v14,*(unsigned long *)(*a1 + 0x30),&v15);
        if (v14 != -1) { // branch-flip
          v81 = v64;
          v80 = v63;
          v83 = v66;
          v82 = v65;
          v85 = v68;
          v84 = v67;
          v87 = v70;
          v86 = v69;
          v89 = v72;
          v88 = v71;
          v74._0_5_ = (undefined5)CONCAT41(v57,v56);
          v73 = v55;
          v15 = v14;
          v75 = v58;
          v79 = v62;
          v78 = v61;
          v77 = v60;
          v76 = v59;
        }
        else {
          (**(void **)(*(long *)(*a1 + 0x38) + 0x218))(&v14,*(unsigned long *)(*a1 + 0x30));
          if (v14 == -1) {
            if (!(v55 & 1)) {
              v35 = *a1;
              if (0x7fffffffffffffff <= *(unsigned long *)(v35 + 0xe8)) {
                __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095f0a28);
              }
              if (!*(long *)(v35 + 0x108)) {
                (**(void **)(*(long *)(v35 + 0x38) + 0x150))(&v14,*(unsigned long *)(v35 + 0x30),1);
                if (v14 == -1) {
                  v35 = CONCAT35(v58,CONCAT41(v57,v56));
                  v22 = CONCAT35(v62,v61) != 0;
                  if (v35)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v60,v59),v35 << 3,8);
                  goto label_101cfeff8;
                }
                v73 = v55;
                v74._0_5_ = (undefined5)CONCAT41(v57,v56);
                v81 = v64;
                v80 = v63;
                v83 = v66;
                v82 = v65;
                v85 = v68;
                v84 = v67;
                v87 = v70;
                v86 = v69;
                v89 = v72;
                v88 = v71;
                v77 = v60;
                v76 = v59;
                v75 = v58;
                v79 = v62;
                v78 = v61;
                v15 = v14;
                goto label_101cff770;
              }
            }
            v22 = 1;
            goto label_101cfeff8;
          }
          v74._0_5_ = (undefined5)CONCAT41(v57,v56);
          v76 = v59;
          v75 = v58;
          v78 = v61;
          v77 = v60;
          v80 = v63;
          v79 = v62;
          v82 = v65;
          v81 = v64;
          v84 = v67;
          v83 = v66;
          v88 = v71;
          v87 = v70;
          v86 = v69;
          v85 = v68;
          v89 = v72;
          v15 = v14;
          v73 = v55;
        }
label_101cff770:
        *(unsigned long *)&a0[8] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorE4fromCsf6Ugp14WWaS_9delta_app(&v15);
        *a0 = 0xff;
        v35 = **(long **)a4;
        **(long **)a4 = v35 + -1;
        LORelease();
      }
      else {
label_101cfeff8:
        *(unsigned long *)&v6[8] = v39;
        *(unsigned long *)v6 = v29;
        *(char (*)[16])&a0[3] = *(unsigned __int128 *)v6;
        *a0 = 1;
        a0[1] = v32;
        a0[2] = v22;
        *(unsigned long *)&a0[0x18] = v41;
        v35 = **(long **)a4;
        **(long **)a4 = v35 + -1;
        LORelease();
      }
      goto label_101cfeee8;
    }
    *(unsigned long *)&a0[8] = CONCAT44(v55,v14);
  }
  *a0 = 0xff;
  v35 = **(long **)a4;
  **(long **)a4 = v35 + -1;
  LORelease();
label_101cfeee8:
  if (v35 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsjoeLmEi3xZd_10async_task8runnable8RunnableNtCshe69um9x0vu_9scheduler12RunnableMetaEEEp6OutputuNtNtBO_6marker4SyncNtB33_4SendEL_E9drop_slowB2d_(a4);
  }
  v25 = *(long **)&a4[4];
  v35 = *v25;
  *v25 = v35 + -1;
  LORelease();
  if (v35 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1z_3app3AppEEp6OutputINtNtBR_6option6OptionINtNtBR_6result6ResultIBx_NtNtB1z_6assets11RenderImageENtNtNtB1z_8elements3img15ImageCacheErrorEEEL_E9drop_slowB1z_(&a4[4]);
    return;
  }
  return;
}
