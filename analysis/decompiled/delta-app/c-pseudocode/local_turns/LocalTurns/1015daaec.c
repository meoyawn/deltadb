// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <local_turns::LocalTurns>::new
// Address: 0x1015daaec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns3new(struct_85 *a0,void *a1,unsigned long *a2,unsigned long a3,void *a4,unsigned long a5,unsigned long a6,unsigned long a7,struct_16 *a8,unsigned long *a9,char (*a10)[16],unsigned long a11,unsigned long a12,unsigned long a13,unsigned long a14,char (*a15)[16],char (*a16)[16],unsigned long a17,unsigned long *a18)
{
  long *v1; // x10
  unsigned int v2; // stack - 0x40cc | w9
  unsigned int v3; // stack - 0x40d0 | w8
  char v4; // stack - 0x40f4 | w8
  char v5 [16]; // q3 | stack - 0x16a8 | stack - 0x16b0
  char v6 [16]; // q2 | stack - 0x1698 | stack - 0x16a0
  char v7 [16]; // q1 | q3 | ram 0x1095a4c48 | stack - 0x1641 | stack - 0x1678 | stack - 0x1680 | x1:x0
  char v8 [16]; // q2 | stack - 0x1651 | stack - 0x1658 | stack - 0x1660
  char v9 [16]; // q0 | stack - 0x1641 | stack - 0x1648 | stack - 0x1649 | stack - 0x1650
  char v10 [16]; // stack - 0x16c8
  char v11 [16]; // stack - 0x16c8
  unsigned long *v12; // stack + 0x0 | x24
  char (*v13)[16]; // stack + 0x8 | x25
  unsigned long v14; // stack + 0x10 | x23
  unsigned long v15; // stack + 0x18 | x19
  unsigned long v16; // stack + 0x20 | x20
  unsigned long v17; // stack + 0x28 | stack - 0x4118 | x8
  unsigned long *v18; // stack + 0x48 | stack - 0x40c8 | x19 | x20 | x8
  char v19 [16]; // q0 | stack - 0x40c0
  char v20 [16]; // d0 | q0 | q1 | q2 | stack - 0x16d0 | stack - 0x40c0
  char v21 [16]; // d0 | q0 | stack - 0x2ba0
  long *v22; // d0 | stack - 0x1758 | x0 | x22 | x26 | x8
  char v23 [4032]; // stack - 0x4020
  unsigned long v24; // q1 | stack - 0x2b88
  unsigned long v25; // d0 | stack - 0x2bb0
  unsigned long *v26; // stack - 0x4028 | x0 | x22 | x23 | x8
  char v27 [32]; // stack - 0x16f0
  unsigned long v28; // d1 | stack - 0xa8
  char v29 [16]; // d1 | q0 | q1 | ram 0x107d9c440 | stack - 0x1750 | x0
  char (*v30)[16]; // stack - 0x88 | x0 | x24
  char v31 [16]; // q0 | stack - 0x1770
  unsigned long *v32; // x0 | x21
  unsigned long *v33; // stack - 0x4028 | x0 | x22 | x23 | x8
  void *v34; // x0 | x25
  struct_86 *v35; // x0
  char (*v36)[16]; // stack + 0x30 | stack - 0x4120 | x0 | x24 | x8
  unsigned long *v37; // x0 | x25
  struct_12 *v38; // x0 | x26 | x8
  char (*v39)[16]; // stack + 0x38 | stack - 0x4110 | x0 | x20 | x26 | x8
  long *v40; // x1
  long v41; // x1
  long v42; // tmp_ldxn | x0 | x8
  void *v43; // pc | x9
  long *v44; // stack - 0x1758 | x0 | x22 | x26
  unsigned long v45; // stack - 0x4108 | x20 | x28 | x9
  char v46 [16]; // d0 | q0
  char v47 [16]; // d0 | q0
  unsigned long v48; // d0 | q0
  unsigned long v49; // d1 | q0
  unsigned long v50; // q0
  unsigned long v51; // q1
  char v52 [16]; // q1 | stack - 0x40b0
  unsigned long v53; // d0 | stack - 0x40a0
  unsigned long v54; // q0 | stack - 0x4098
  unsigned long v55; // d1 | stack - 0x4090
  unsigned long v56; // q1 | stack - 0x4088
  unsigned long v57; // d0 | stack - 0x4080
  unsigned long v58; // q0 | stack - 0x4078
  unsigned long v59; // d1 | stack - 0x4070
  unsigned long v60; // q1 | stack - 0x4068
  unsigned long v61; // d0 | stack - 0x4060
  unsigned long v62; // q0 | stack - 0x4058
  unsigned long v63; // d1 | stack - 0x4050
  unsigned long v64; // q1 | stack - 0x1658 | stack - 0x4048
  unsigned long v65; // d0 | stack - 0x1650 | stack - 0x4040
  unsigned long v66; // q0 | stack - 0x1648 | stack - 0x4038
  unsigned long v67; // stack - 0x4030 | x8
  unsigned long v68; // stack - 0x3060
  unsigned long v69; // d0 | stack - 0x2c00
  unsigned long v70; // q0 | stack - 0x2bf8
  struct_16 v71; // q1 | stack - 0x2bf0
  struct_16 v72; // q0 | stack - 0x2be0
  unsigned long v73; // d0 | stack - 0x2bd0
  unsigned long v74; // q0 | stack - 0x2bc8
  unsigned long v75; // d1 | stack - 0x2bc0
  unsigned long v76; // q1 | stack - 0x2bb8
  unsigned long v77; // q0 | stack - 0x2ba8
  unsigned long v78; // d1 | stack - 0x2b90 | x8
  char v79 [16]; // q1 | stack - 0x2b80
  char v80 [16]; // q0 | stack - 0x2b70
  unsigned long v81; // d0 | stack - 0x2b60
  unsigned long v82; // q0 | stack - 0x2b58
  unsigned long v83; // d1 | stack - 0x2b50
  unsigned long v84; // q1 | stack - 0x2b48
  unsigned long v85; // d0 | stack - 0x2b40
  unsigned long v86; // q0 | stack - 0x2b38
  unsigned long v87; // stack - 0x2060
  unsigned long **v88; // stack - 0x1780 | x8
  unsigned long *v89; // stack - 0x1778 | x0 | x21
  unsigned long v90; // stack - 0x1760 | x8
  unsigned long v91; // d0 | q1 | stack - 0x1740
  unsigned long v92; // d1 | stack - 0x1738 | stack - 0xa8
  unsigned long v93; // q1 | stack - 0x1730 | stack - 0xa0
  char v94 [16]; // q0 | q2 | stack - 0x1728 | stack - 0x98
  unsigned long v95; // d0 | stack - 0x1718
  unsigned long v96; // q0 | stack - 0x1710
  unsigned long v97; // d1 | stack - 0x1708
  unsigned long v98; // q1 | stack - 0x1700
  unsigned long v99; // stack - 0x16f8 | x8
  char v100 [16]; // d0 | q0 | q1 | q3 | stack - 0x16c0 | stack - 0x40b0
  unsigned long v101; // d0 | stack - 0x16b0 | stack - 0x40a0
  unsigned long v102; // q0 | stack - 0x16a8 | stack - 0x4098
  unsigned long v103; // d1 | d3 | stack - 0x16a0 | stack - 0x4090
  unsigned long v104; // q1 | q3 | stack - 0x1698 | stack - 0x4088
  unsigned long v105; // d0 | d2 | stack - 0x1690 | stack - 0x4080
  unsigned long v106; // q0 | q2 | stack - 0x1688 | stack - 0x4078
  unsigned long v107; // d1 | d3 | stack - 0x1680 | stack - 0x4070
  unsigned long v108; // q1 | q3 | stack - 0x1678 | stack - 0x4068
  unsigned long v109; // d0 | stack - 0x1670 | stack - 0x4060 | x8
  unsigned long v110; // q0 | stack - 0x1668 | stack - 0x4058
  unsigned long v111; // d1 | stack - 0x1660 | stack - 0x4050
  undefined7 v112; // stack - 0x1658
  char v113; // stack - 0x1651
  undefined7 v114; // stack - 0x1650
  char v115; // stack - 0x1649
  undefined7 v116; // stack - 0x1648
  char v117; // stack - 0x1641
  unsigned long v118; // stack - 0x1640 | stack - 0x4030 | x8
  undefined7 v119; // stack - 0x1638
  long *v120; // d0 | stack - 0x1540 | stack - 0x1758
  unsigned long v121; // q0 | stack - 0x1538 | stack - 0x1750
  unsigned long v122; // d1 | stack - 0x1530 | stack - 0x1748
  unsigned long v123; // q1 | stack - 0x1528 | stack - 0x1740
  char v124 [16]; // q0 | stack - 0x1510 | stack - 0x1728
  unsigned long v125; // d0 | stack - 0x1500 | stack - 0x1718
  unsigned long v126; // q0 | stack - 0x14f8 | stack - 0x1710
  unsigned long v127; // d1 | stack - 0x14f0 | stack - 0x1708
  unsigned long v128; // q1 | stack - 0x14e8 | stack - 0x1700
  unsigned long v129; // stack - 0x14e0 | stack - 0x16f8 | x8
  unsigned long v130; // stack - 0x1060
  unsigned long v131; // q1 | stack - 0xa0
  char v132 [16]; // q2 | stack - 0x98
  unsigned long *v133; // stack - 0x80 | x0 | x25
  char (*v134)[16]; // stack - 0x78 | x0 | x26
  
  v130 = 0;
  v87 = 0;
  v68 = 0;
  v61 = 0;
  __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools25create_base_tool_registry(v19,a17);
  v42 = ((long *)a4)[2];
  v43 = ((void **)a4)[7];
  if ((*v43)(a3 + (v42 - 1U & 0xfffffffffffffff0U) + 0x10))
    __RINvMsd_CsjRfj4QlNGuc_5toolsNtB6_12ToolRegistry3addNtNtB6_14delta_settings17DeltaSettingsToolECsaMBZRxWanwt_11local_turns(v19);
  v109 = v61;
  v110 = v62;
  v111 = v63;
  v113 = (char)((unsigned long)v64 >> 0x38);
  v112 = (undefined7)v64;
  v115 = (char)((unsigned long)v65 >> 0x38);
  v114 = (undefined7)v65;
  v117 = (char)((unsigned long)v66 >> 0x38);
  v116 = (undefined7)v66;
  v118 = v67;
  v101 = v53;
  v102 = v54;
  v103 = v55;
  v104 = v56;
  v105 = v57;
  v106 = v58;
  v107 = v59;
  v108 = v60;
  memcpy(&v20,&v19,0x10);
  memcpy(&v100,&v52,0x10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v32 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8);
  if (v32) { // branch-flip
    v18 = a18;
    v32[1] = 1;
    v32[0xe] = v109;
    v32[0xf] = v110;
    v32[0x10] = v111;
    v32[0x11] = CONCAT17(v113,v112);
    v32[0x12] = CONCAT17(v115,v114);
    v32[0x13] = CONCAT17(v117,v116);
    v32[0x14] = v118;
    v32[6] = v101;
    v32[7] = v102;
    v32[8] = v103;
    v32[9] = v104;
    v32[10] = v105;
    v32[0xb] = v106;
    v32[0xc] = v107;
    v32[0xd] = v108;
    *(char (*)[16])&v32[2] = *(unsigned __int128 *)v20;
    *(char (*)[16])&v32[4] = *(unsigned __int128 *)v100;
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,a1);
    v39 = a16;
    v36 = a15;
    v2 = *(unsigned int *)&v18[1];
    v3 = ((unsigned int *)v18)[3];
    v45 = v18[2];
    if ((v45 != 0xffffffffffffffff) && (v42 = *(long *)(v45 + 8), *(long *)(v45 + 8) = v42 + 1, v42 < 0)) {
      (*(void *)SoftwareBreakpoint(1,0x1015db37c))(); // jump-as-call, return-dupe
      return;
    }
    *v32 = 2;
    __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeCsaMBZRxWanwt_11local_turns(v21,a15,*(unsigned long *)a15[1]);
    v22 = (long *)(*(long *)*v39 + 0x10);
    *(unsigned __int128 *)v7 = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedbEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECsaMBZRxWanwt_11local_turns(&v22);
    v40 = SUB168(*(unsigned __int128 *)v7,8);
    v44 = SUB168(*(unsigned __int128 *)v7,0);
    if (v40) {
      v42 = *v44;
      *v44 = v42 + 1;
      if (v42 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x1015db37c))();
        return;
      }
      v1 = (long *)*v40;
      if (v1 == &v44[2])
        *v40 = 3;
      if (v1 != &v44[2]) {
        v42 = *v44;
        *v44 = v42 + -1;
        LORelease();
        if (v42 == 1) {
          DataMemoryBarrier(2,1);
          v22 = v44;
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedbEE9drop_slowCsaMBZRxWanwt_11local_turns(&v22);
        }
      }
    }
    *(long *)v39[1] = v44[2];
    v4 = *(char *)&v44[3];
    v22 = v44;
    memcpy(v23,v20,0x1420);
    v73 = *a2;
    v74 = a2[1];
    v75 = a2[2];
    v76 = a2[3];
    v69 = a8->field_0x0;
    v70 = a8->field_0x8;
    v71 = a8[1];
    v72 = a8[2];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v33 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1578,8);
    if (!v33) goto label_1015db330;
    v17 = a14;
    v16 = a13;
    v15 = a12;
    v14 = a11;
    v13 = a10;
    v12 = a9;
    *v33 = 1;
    v33[1] = 1;
    memcpy(&v33[2],v23,0x1470);
    *(unsigned int *)&v33[0x290] = v2;
    *(unsigned int *)((long)v33 + 0x1484) = v3;
    v33[0x291] = v45;
    v48 = v18[4];
    v33[0x292] = v18[3];
    v33[0x293] = v48;
    v33[0x294] = a3;
    v33[0x295] = (unsigned long)a4;
    v33[0x296] = a5;
    v33[0x297] = a6;
    v33[0x298] = a7;
    v48 = v12[1];
    v49 = v12[2];
    v51 = v12[3];
    v33[0x299] = *v12;
    v33[0x29a] = v48;
    v33[0x29b] = v49;
    v33[0x29c] = v51;
    v48 = *(unsigned long *)v13[1];
    v49 = *(unsigned long *)&v13[1][8];
    *(char (*)[16])&v33[0x29d] = *v13;
    v33[0x29f] = v48;
    v33[0x2a0] = v49;
    v33[0x2a1] = v14;
    v33[0x2a2] = v15;
    v33[0x2a3] = v16;
    v33[0x2a4] = v17;
    v33[0x2a5] = (unsigned long)v32;
    *(char (*)[16])&v33[0x2a6] = *(unsigned __int128 *)v21;
    v33[0x2a8] = v78;
    v33[0x2a9] = 0;
    v33[0x2ab] = 0;
    *(char *)&v33[0x2ac] = 0xff;
    *(char *)&v33[0x2ae] = v4;
    v26 = v33;
    v42 = *v44;
    *v44 = v42 + -1;
    LORelease();
    if (v42 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedbEE9drop_slowCsaMBZRxWanwt_11local_turns(&v22);
    }
    __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread24generation_state_changes(&v24,a1);
    *(unsigned __int128 *)v21 = *v39;
    v78 = *(unsigned long *)v39[1];
    if ((v45 != 0xffffffffffffffff) && (v42 = *(long *)(v45 + 8), *(long *)(v45 + 8) = v42 + 1, v42 < 0)) {
      (*(void *)SoftwareBreakpoint(1,0x1015db37c))();
      return;
    }
    v44 = (long *)*v18;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&v22,v44,0x1095a6b78);
    v125 = v95;
    v126 = v96;
    v127 = v97;
    v128 = v98;
    v129 = v99;
    v120 = v22;
    v121 = *(unsigned long *)v29;
    v122 = *(unsigned long *)&v29[8];
    v123 = v91;
    memcpy(&v124,&v94,0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v34 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x290,8);
    if (!v34) goto label_1015db33c;
    memcpy(v34,v20,0x1f8);
    ((unsigned int *)v34)[0x7e] = v2;
    ((unsigned int *)v34)[0x7f] = v3;
    ((unsigned long *)v34)[0x40] = v45;
    v50 = v18[4];
    *(unsigned long *)((long)v34 + 0x208) = v18[3];
    ((unsigned long *)v34)[0x42] = v50;
    ((unsigned long *)v34)[0x4b] = v81;
    ((unsigned long *)v34)[0x4c] = v82;
    ((unsigned long *)v34)[0x4d] = v83;
    ((unsigned long *)v34)[0x4e] = v84;
    ((unsigned long *)v34)[0x4f] = v85;
    ((unsigned long *)v34)[0x50] = v86;
    ((unsigned long *)v34)[0x43] = *(unsigned long *)v21;
    ((unsigned long *)v34)[0x44] = *(unsigned long *)&v21[8];
    ((unsigned long *)v34)[0x45] = v78;
    ((unsigned long *)v34)[0x46] = v24;
    *(char (*)[16])((long)v34 + 0x238) = *(unsigned __int128 *)v79;
    *(char (*)[16])((long)v34 + 0x248) = *(unsigned __int128 *)v80;
    ((char *)v34)[0x288] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = (struct_86 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (!v35) goto label_1015db348;
    v35->field_0x0 = v34;
    v35->field_0x8 = 0x1095a48f8;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(&v25,&v44[0x53],v35,0x1095a4918,0x1095a6b78);
    memcpy(v21,a1,0x1420);
    v88 = &v26;
    v89 = v32;
    *(unsigned __int128 *)v31 = *v36;
    v90 = *(unsigned long *)v36[1];
    v44[0xad] = v44[0xad] + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs9gzNNEMJy83_12delta_runner12thread_turns11ThreadTurnsECsaMBZRxWanwt_11local_turns(v27,&v44[5]);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v28,v27);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v29,v27);
    v33 = v26;
    v45 = *v26;
    *v26 = v45 + 1;
    v22 = v44;
    if (0xffffffffffffffff <= v45) {
      (*(void *)SoftwareBreakpoint(1,0x1015db37c))();
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v36 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8);
    if (!v36) goto label_1015db354;
    __RNvXs_NtCsjRfj4QlNGuc_5tools17diff_highlightingNtB4_20DiffHighlighterCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&v20[8]);
    *(unsigned long *)&v10[8] = 0;
    *(unsigned long *)v10 = *(unsigned long *)&v20[8];
    *(unsigned __int128 *)v20 = *(unsigned __int128 *)v10 << 0x40;
    *(unsigned long *)&v7[8] = v108;
    *(unsigned long *)v7 = v107;
    *(unsigned long *)v36[4] = v103;
    *(unsigned long *)&v36[4][8] = v104;
    *(unsigned long *)v36[5] = v105;
    *(unsigned long *)&v36[5][8] = v106;
    v36[6] = *(unsigned __int128 *)v7;
    v36[2] = *(unsigned __int128 *)v100;
    *(unsigned long *)v36[3] = v101;
    *(unsigned long *)&v36[3][8] = v102;
    *(unsigned long *)&v46[8] = 1;
    *(unsigned long *)v46 = 1;
    *v36 = *(unsigned __int128 *)v46;
    v36[1] = *(unsigned __int128 *)v20;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v37 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(200,8);
    if (!v37) goto label_1015db360;
    v38 = (struct_12 *)(*dat_1099fcff8)();
    if (v38->field_0x10 != '\x01') { // branch-flip
      *(unsigned __int128 *)v7 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v41 = SUB168(*(unsigned __int128 *)v7,8);
      v42 = SUB168(*(unsigned __int128 *)v7,0);
      v38->field_0x8 = v41;
      v38->field_0x10 = 1;
    }
    else {
      v42 = v38->field_0x0;
      v41 = v38->field_0x8;
    }
    memcpy(&v7,&dat_1095a4c48,0x10);
    v114 = (undefined7)((unsigned long)dat_1095a4c38 >> 8);
    v113 = (char)dat_1095a4c38;
    v116 = (undefined7)((unsigned long)dat_1095a4c40 >> 8);
    v115 = (char)dat_1095a4c40;
    *v37 = 1;
    v37[1] = 1;
    memcpy(&v8[8],&v112,7);
    *(unsigned long *)v8 = v111;
    v8[0xf] = v113;
    *(unsigned long *)((long)v37 + 0x79) = v109;
    *(unsigned long *)((long)v37 + 0x81) = v110;
    *(unsigned long *)((long)v37 + 0x39) = v101;
    *(unsigned long *)((long)v37 + 0x41) = v102;
    *(unsigned long *)((long)v37 + 0x49) = v103;
    *(unsigned long *)((long)v37 + 0x51) = v104;
    *(unsigned long *)((long)v37 + 0x59) = v105;
    *(unsigned long *)((long)v37 + 0x61) = v106;
    *(unsigned long *)((long)v37 + 0x69) = v107;
    *(unsigned long *)((long)v37 + 0x71) = v108;
    *(unsigned long *)((long)v37 + 0x19) = *(unsigned long *)v20;
    *(unsigned long *)((long)v37 + 0x21) = *(unsigned long *)&v20[8];
    *(char (*)[16])((long)v37 + 0x29) = *(unsigned __int128 *)v100;
    v38->field_0x0 = v42 + 1;
    v119 = SUB167(*(unsigned __int128 *)v7,9);
    v118 = SUB168(*(unsigned __int128 *)v7,1);
    v117 = SUB161(*(unsigned __int128 *)v7,0);
    v37[2] = 0;
    *(char *)&v37[3] = 0xff;
    *(char (*)[16])&v37[0x15] = *(unsigned __int128 *)v7;
    *(char (*)[16])((long)v37 + 0x89) = *(unsigned __int128 *)v8;
    v9[7] = v115;
    memcpy(&v9,&v114,7);
    memcpy(&v9[8],&v116,7);
    v9[0xf] = v117;
    *(char (*)[16])((long)v37 + 0x99) = *(unsigned __int128 *)v9;
    v37[0x17] = v42;
    v37[0x18] = v41;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v39 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8);
    if (v39) {
      __RNvXs6_CsjRfj4QlNGuc_5toolsNtB5_15ToolOutputCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&v20[8]);
      *(unsigned long *)&v11[8] = 0;
      *(unsigned long *)v11 = *(unsigned long *)&v20[8];
      *(unsigned __int128 *)v20 = *(unsigned __int128 *)v11 << 0x40;
      *(unsigned long *)&v6[8] = v104;
      *(unsigned long *)v6 = v103;
      *(unsigned long *)&v5[8] = v102;
      *(unsigned long *)v5 = v101;
      v39[4] = *(unsigned __int128 *)v6;
      *(unsigned long *)v39[5] = v105;
      *(unsigned long *)&v39[5][8] = v106;
      *(unsigned long *)v39[6] = v107;
      *(unsigned long *)&v39[6][8] = v108;
      *(unsigned long *)v39[2] = *(unsigned long *)v100;
      *(unsigned long *)&v39[2][8] = *(unsigned long *)&v100[8];
      v39[3] = *(unsigned __int128 *)v5;
      *(unsigned long *)&v47[8] = 1;
      *(unsigned long *)v47 = 1;
      *(unsigned long *)v39[7] = v109;
      *v39 = *(unsigned __int128 *)v47;
      v39[1] = *(unsigned __int128 *)v20;
      v30 = v36;
      v133 = v37;
      v134 = v39;
      __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns3new(v20,v21,v33,0x1095a61e0,v32,&v30,v31,0,0);
      if (*(unsigned long *)&v29[8] != -1) {
        v42 = *(long *)(*(unsigned long *)&v29[8] + 8);
        *(long *)(*(unsigned long *)&v29[8] + 8) = v42 + -1;
        LORelease();
        if (v42 == 1) {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v29[8],0x50,8);
        }
      }
      if (v44[0x29]) // branch-flip
        v91 = *(unsigned long *)(v44[0x28] + v44[0x29] * 8 + -8);
      else {
        v91 = 0;
      }
      v92 = v28;
      v93 = v131;
      memcpy(&v94,&v132,0x10);
      memcpy(&v29,&dat_107d9c440,0x10);
      v22 = (long *)CONCAT44(((unsigned int *)&v22)[1],5);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v44,&v22);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs9gzNNEMJy83_12delta_runner12thread_turns11ThreadTurnsECsaMBZRxWanwt_11local_turns(&v22,&v44[5],v27,v20);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v44);
      *(unsigned __int128 *)v7 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCsaMBZRxWanwt_11local_turns10LocalTurnsE9subscribeNtNtCs9gzNNEMJy83_12delta_runner12thread_turns11ThreadTurnsNtB1L_16ThreadTurnsEventNCNvMs4_BV_BT_3news_0EBV_(v18,&v22);
      a0->field_0xb0 = v25;
      a0->field_0xb8 = v77;
      a0->field_0xc8 = v22;
      a0->field_0xd0 = *(unsigned long *)v29;
      a0->field_0xc0 = v26;
      a0->field_0xd8 = *(unsigned long *)&v29[8];
      a0->field_0xe0 = v91;
      a0->field_0x0 = 0;
      a0->field_0xe8 = 0;
      a0->field_0x18 = 0;
      a0->field_0x70 = 0xff;
      a0->field_0x80 = 0xff;
      a0->field_0x90 = 0xff;
      a0->field_0xa0 = 0xff;
      a0->field_0x100 = SUB168(*(unsigned __int128 *)v7,0);
      a0->field_0x108 = SUB168(*(unsigned __int128 *)v7,8);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
label_1015db330:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1578);
label_1015db33c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x290);
label_1015db348:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
label_1015db354:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
label_1015db360:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,200);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
  (*(void *)SoftwareBreakpoint(1,0x1015db37c))();
  return;
}
