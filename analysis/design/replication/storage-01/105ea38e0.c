// Generated c pseudocode; not original source.
// Address: 0x105ea38e0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend36acknowledge_history_replication_packB9_(unsigned int *a0,long a1,void *a2) // return-dupe x3
{
  char (*v1)[16]; // stack - 0x100 | stack - 0xd8 | stack - 0xe0 | x27 | x28 | x8
  char v2; // stack - 0x40c | w0 | w8
  char v3 [16]; // q0 | ram 0x1091df25e | ram 0x1091df25f
  char v4 [16]; // q0 | stack - 0x334 | stack - 0x338 | stack - 0x33c | stack - 0x340
  char v5 [16]; // q0 | q2 | stack - 0x32c | stack - 0x330 | stack - 0x334 | stack - 0x338 | stack - 0x33b | stack - 0x340
  long v6; // x21
  char v7 [16]; // q0 | q1 | stack - 0x150 | stack - 0x32c | stack - 0x330 | stack - 0x334 | stack - 0x338 | x1:x0
  char v8 [16]; // q0 | stack - 0x32c | stack - 0x330 | stack - 0x334 | stack - 0x338
  char v9 [16]; // q0 | stack - 0x32c | stack - 0x330 | stack - 0x334 | stack - 0x338
  undefined16 v10 [2]; // q0 | stack - 0x1e0 | stack - 0x1e4 | stack - 0x32c | stack - 0x330 | stack - 0x360 | x1 | x8
  char v11 [16]; // q0 | stack - 0x32c | stack - 0x330 | stack - 0x334 | stack - 0x338
  char v12 [16]; // q0 | stack - 0x32c | stack - 0x330 | stack - 0x334 | stack - 0x338
  char v13 [16]; // q0 | stack - 0x328 | stack - 0x32c | stack - 0x330 | stack - 0x334
  long v14; // stack - 0x448 | x1 | x8 | x9
  char (*v15)[16]; // stack - 0x318 | stack - 0x418 | x1 | x8
  unsigned long v16; // stack - 0x310 | stack - 0x420 | x2 | x9
  char **v17; // stack - 0x108 | stack - 0xd0 | x9
  char v18 [16]; // q0 | stack - 0x1e4 | stack - 0x1e8 | stack - 0x1ec | stack - 0x1f0 | stack - 0x260
  char v19 [16]; // q0 | stack - 0x1e4 | stack - 0x1e8 | stack - 0x1ec | stack - 0x1f0 | stack - 0x320
  char v20 [16]; // q0 | stack - 0x1d8 | stack - 0x1dc | stack - 0x1e0 | stack - 0x1e4 | stack - 0x324 | stack - 0x328 | stack - 0x32c | stack - 0x330
  char v21 [16]; // q1 | stack - 0x1d4 | stack - 0x1d8 | stack - 0x1dc | stack - 0x1e0 | stack - 0x250
  char v22 [8]; // d1 | q0 | stack - 0x1d4 | stack - 0x1d8 | stack - 0xf8
  char v23 [16]; // q1 | stack - 0x1d4 | stack - 0x1d8 | stack - 0x310
  char v24 [16]; // q0 | stack - 0x1b8 | stack - 0x1c0
  long *v25; // stack - 0x3d0 | x21
  unsigned int v26; // stack - 0x1e0 | stack - 0x1ec | stack - 0x1f0 | stack - 0x340
  unsigned int v27; // stack - 0x1dc | stack - 0x1ec | stack - 0x33c
  unsigned int v28; // stack - 0x334 | stack - 0x338
  unsigned int v29; // stack - 0x1e8 | stack - 0x334
  unsigned int v30; // stack - 0x334
  unsigned int v31; // stack - 0x1e8 | stack - 0x1f0
  unsigned int v32; // stack - 0x1e4 | stack - 0x1ec
  char (*v33)[16]; // stack - 0x328 | stack - 0x408 | x0 | x1 | x28 | x8
  unsigned int v34; // stack - 0x1e0 | stack - 0x1f0 | stack - 0x340 | w8
  long *v35; // stack - 0x3d0 | x10 | x21 | x8
  char v36 [24]; // stack - 0x3a8
  char v37 [24]; // stack - 0x400
  unsigned int v38; // stack - 0x1e8 | stack - 0x1f0 | stack - 0x33c | w8
  char v39 [24]; // stack - 0x3e8
  unsigned int v40; // stack - 0x1dc | stack - 0x328
  char v41 [24]; // stack - 0x390
  char v42 [24]; // stack - 0x3c8
  char *v43; // d1 | stack - 0x220 | x8
  unsigned long v44 [4]; // q1 | stack - 0x1e0 | stack - 0x240
  char v45 [24]; // stack - 0x120
  long v46; // d0 | stack - 0x160
  char v47 [24]; // stack - 0x138
  char v48 [24]; // stack - 0x378
  char (*v49)[16]; // d0 | stack - 0x100 | stack - 0x340 | stack - 0xd8 | stack - 0xe0 | x1 | x25 | x8
  char v50 [40]; // d0 | q0 | stack - 0x32c | stack - 0x334 | stack - 0x33c | stack - 0x78 | stack - 0x80 | stack - 0x88 | x8
  long *v51; // q1 | stack - 0xf0 | x8
  char v52 [24]; // d0 | q0 | stack - 0x32c | stack - 0x334 | stack - 0x33c | stack - 0x90 | stack - 0x98 | stack - 0xa0 | x8
  char **v53; // d0 | stack - 0x108 | stack - 0x300 | stack - 0xd0 | x8 | x9
  char *v54; // d0 | stack - 0x218 | stack - 0x320 | stack - 0xc0
  bool v55; // cy | tmpcy
  unsigned long *v56; // x0
  char *v57; // q0 | stack - 0x218 | stack - 0x338 | x0 | x20 | x26
  long v58; // stack - 0x448 | x1 | x8 | x9
  unsigned long v59; // stack - 0x318 | x0 | x1 | x8
  unsigned long *v60; // stack - 0x1e0 | stack - 0x1f0 | stack - 0x320 | stack - 0x340 | stack - 0x428 | x20 | x3 | x9
  unsigned int v61; // stack - 0x1f0 | stack - 0x33c | stack - 0x340 | w8
  int *v62; // stack - 0x330 | x8
  char *v63; // x8
  unsigned long *v64; // stack - 0x1e0 | stack - 0x1f0 | stack - 0x320 | stack - 0x340 | x20 | x9
  unsigned int v65; // stack - 0x1ec | stack - 0x338 | stack - 0x33c | stack - 0x44c | w10 | w20 | w8 | w9
  char (*v66)[16]; // stack - 0x2f8 | x21
  char (*v67)[16]; // stack - 0x100 | stack - 0x2b8 | stack - 0x2d8 | stack - 0x318 | stack - 0x338 | x22
  char (*v68)[16]; // stack - 0x1e8 | stack - 0x1f0 | stack - 0x2b8 | x23
  long v69; // stack - 0xf8 | tmp_ldxn | x0 | x1 | x10 | x26 | x8 | x9
  char (*v70)[16]; // stack - 0xc8 | x26 | x28
  long v71; // stack - 0xb8 | x0 | x1 | x27
  char (*v72)[16]; // stack - 0x2d8 | stack - 0x408 | stack - 0x440 | stack - 0xc8 | stack - 0xd8 | stack - 0xe0 | x0 | x1 | x21 | x25 | x26 | x27 | x28 | x8
  long v73; // stack - 0x460 | x8 | x9
  char (*v74)[16]; // stack - 0x440 | stack - 0x458 | x0 | x21 | x8
  unsigned int v75; // stack - 0x44c | w10 | w20 | w8
  long v76; // stack - 0x448 | x8
  char (*v77)[16]; // stack - 0x440 | x0 | x21 | x8
  long v78; // stack - 0x438 | x21 | x8 | x9
  long v79; // stack - 0x430 | x19 | x8
  char (*v80)[16]; // stack - 0x408 | stack - 0x440 | x0 | x1 | x21 | x28 | x8
  unsigned int v81; // stack - 0x2ef | stack - 0x3b0 | w17 | w9
  undefined3 v82; // stack - 0x3ac
  unsigned int v83; // stack - 0x1dc | stack - 0x1ec | stack - 0x1f0 | stack - 0x33c | w10 | w9
  unsigned int v84; // stack - 0x1ec | stack - 0x338
  unsigned int v85; // stack - 0x1e8 | stack - 0x334
  unsigned int v86; // stack - 0x1e4 | stack - 0x330
  unsigned int v87; // stack - 0x1e0 | stack - 0x32c
  unsigned int v88; // stack - 0x1d8 | stack - 0x324
  int v89; // stack - 0x320 | w8
  unsigned int v90; // stack - 0x31c
  undefined5 v91; // stack - 0x318
  undefined3 v92; // stack - 0x313
  undefined5 v93; // stack - 0x310
  undefined3 v94; // stack - 0x30b
  undefined5 v95; // stack - 0x308
  undefined3 v96; // stack - 0x303
  unsigned int v97; // stack - 0x300
  unsigned int v98; // stack - 0x2fc | w9
  char (*v99)[16]; // stack - 0x2f8 | x16 | x21 | x8 | x9
  unsigned long v100; // d1 | stack - 0x2ef | stack - 0x2f0 | stack - 0x3b0 | stack - 0xf8 | w17 | w9
  long *v101; // q1 | stack - 0x2e8 | stack - 0xf0
  unsigned long v102; // stack - 0x2e0
  char (*v103)[16]; // stack - 0x100 | stack - 0x2b8 | stack - 0x2d8 | stack - 0x318 | stack - 0x328 | stack - 0x338 | x1 | x22 | x27 | x28 | x8
  unsigned long v104; // stack - 0x2c0
  char (*v105)[16]; // stack - 0x100 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x2b8 | stack - 0x2d8 | stack - 0x318 | stack - 0x338 | x22 | x23
  unsigned long v106; // stack - 0x2a0
  unsigned long v107; // stack - 0x298
  char *v108; // d1 | stack - 0x220 | stack - 0x280
  char *v109; // q1 | stack - 0x218 | stack - 0x278
  char *v110; // d0 | q0 | q1 | stack - 0x218 | stack - 0x338 | stack - 0xc0 | x26
  long v111; // d1 | q0 | stack - 0x210 | stack - 0x330 | stack - 0xb8
  unsigned long v112; // q1 | stack - 0x208 | stack - 0x328
  unsigned long v113; // stack - 0x200 | x0
  unsigned long v114; // stack - 0x1f8 | x1
  unsigned int v115; // stack - 0x1e4 | stack - 0x1ec | stack - 0x338 | w9
  unsigned int v116; // stack - 0x1e8 | stack - 0x1f0 | stack - 0x334
  unsigned int v117; // stack - 0x1e4 | stack - 0x1ec | stack - 0x330
  unsigned int v118; // stack - 0x1e0 | stack - 0x32c
  unsigned int v119; // stack - 0x1dc | stack - 0x328
  unsigned int v120; // stack - 0x1d8 | stack - 0x324
  unsigned int v121; // stack - 0x1d4
  long v122; // d1 | stack - 0x1d0 | x10
  long v123; // q1 | stack - 0x1c8
  unsigned long v124; // stack - 0x1c0
  unsigned long v125; // stack - 0x1b8
  long v126; // stack - 0x1b0 | x11
  unsigned long v127; // stack - 0x1a8
  unsigned long v128; // stack - 0x198
  unsigned long v129; // stack - 0x190
  unsigned long v130; // stack - 0x180
  unsigned long v131; // stack - 0x178
  unsigned long v132; // stack - 0x168
  unsigned long v133; // q0 | stack - 0x158
  undefined5 v134; // stack - 0x150
  undefined3 v135; // stack - 0x14b | stack - 0x333
  undefined5 v136; // stack - 0x148
  undefined3 v137; // stack - 0x143
  char (*v138)[16]; // q0 | stack - 0x100
  long v139; // stack - 0x1d0 | stack - 0xe8 | x10
  char (*v140)[16]; // q0 | stack - 0x100 | stack - 0x2d8 | stack - 0x338 | stack - 0x408 | stack - 0xc8 | stack - 0xd8 | stack - 0xe0 | x0 | x1 | x26 | x27 | x28 | x8
  char **v141; // d1 | stack - 0x108 | stack - 0x330 | stack - 0xd0 | x9
  char (*v142)[16]; // q1 | stack - 0x328 | stack - 0xc8 | x26 | x28
  long v143; // q0 | stack - 0x210 | stack - 0x318 | stack - 0xb8 | x27
  char v144 [16]; // q0 | q1 | stack - 0x208 | stack - 0xb0
  
  v26 = v115;
  v61 = v38;
  v62 = &((int *)a2)[0x1c];
  if (*v62 != 1) {
    v83 = (unsigned long)((long)a2 + 0x30) >> 0x20;
    v34 = (long)a2 + 0x30;
    v85 = 1;
    v84 = 0x6d3c274;
    v87 = (unsigned int)((unsigned long)v62 >> 0x20);
    v86 = (unsigned int)v62;
    v88 = 1;
    v40 = 0x6d3b438;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v37,0x10935ce80,&v34);
    v57 = v37;
label_105ea3d1c:
    v69 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v57);
    *a0 = 10;
    *(long *)&a0[2] = v69;
    return;
  }
  v64 = &((unsigned long *)a2)[7];
  v68 = ((char (**)[16])a2)[2];
  v38 = (unsigned int)v68;
  v31 = v38;
  v115 = (unsigned long)v68 >> 0x20;
  v32 = v115;
  if (v68 != (char (*)[16])*v64) {
    v83 = (unsigned long)((long)a2 + 0x30) >> 0x20;
    v34 = (long)a2 + 0x30;
    v85 = 1;
    v84 = 0x6d3c274;
    v87 = (unsigned int)((unsigned long)&v38 >> 0x20);
    v86 = (unsigned int)&v38;
    v88 = 1;
    v40 = 0x6d3c274;
    v90 = (unsigned int)((unsigned long)v64 >> 0x20);
    v89 = (int)v64;
    v92 = 0;
    v91 = 0x106d3c274;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v39,0x10935ce35,&v34);
    v57 = v39;
    goto label_105ea3d1c;
  }
  v69 = (long)a2 + 0x18;
  v38 = v61;
  v115 = v26;
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v34,a1,v69);
  if (v34 != 0xffffffff) {
    *(long *)&a0[4] = CONCAT44(v87,v86);
    *(long *)&a0[6] = CONCAT44(v88,v40);
    *(long *)&a0[8] = CONCAT44(v90,v89);
    *(long *)&a0[10] = CONCAT35(v92,v91);
    *(long *)&a0[0xc] = CONCAT35(v94,v93);
    *(long *)&a0[0xe] = CONCAT35(v96,v95);
    *(long *)&a0[0x10] = CONCAT44(v98,v97);
    *a0 = v34;
    a0[1] = v83;
    *(long *)&a0[2] = CONCAT44(v85,v84);
    return;
  }
  v35 = (long *)CONCAT44(v85,v84);
  if (v35[0xe] < 0) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v56 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,1);
    if (v56) {
      *v56 = dat_1091f9607;
      v56[1] = dat_1091f960f;
      v56[2] = dat_1091f9617;
      v56[3] = dat_1091f961f;
      *(char (*)[16])&v56[4] = dat_1091f9627;
      v56[6] = dat_1091f9637;
      *a0 = 8;
      v69 = 0x38;
label_105ea3a30:
      *(long *)&a0[2] = v69;
      *(unsigned long **)&a0[4] = v56;
      *(long *)&a0[6] = v69;
      goto label_105ea3cfc;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x38);
    v33 = v80;
label_105ea4b30:
    v80 = v33;
    v115 = (unsigned long)&v43 >> 0x20;
    v38 = (unsigned int)&v43;
    v117 = 1;
    v116 = 0x62ff84c;
    v69 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v38);
    *a0 = 10;
    *(long *)&a0[2] = v69;
label_105ea4bd8:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v49);
label_105ea4be8:
    if (1 <= *(long *)v10[0])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v10[0][8],*(long *)v10[0],1);
label_105ea3fd0:
    v33 = v80;
    if ((v75 & 1) && (v73))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v73 * 0x28,8);
label_105ea3dfc:
    v80 = v33;
    if (v78) {
label_105ea3e00:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v78 * 0x28,8);
    }
label_105ea3e14:
    if (!v79) goto label_105ea3cfc;
    v69 = v79 << 5;
label_105ea3e20:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v69,8);
    goto label_105ea3cfc;
  }
  v64 = &((unsigned long *)a2)[6];
  v67 = (char (*)[16])*v64;
  v71 = ((long *)a2)[5];
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE41history_replication_archive_catalog_entryB9_(&v34,a1,v35[0xe],v71,v67);
  v61 = v34;
  if (v34 != 0xffffffff) {
    *(long *)&a0[10] = CONCAT35(v92,v91);
    *(long *)&a0[0xc] = CONCAT35(v94,v93);
    *(long *)&a0[0xe] = CONCAT35(v96,v95);
    *(long *)&a0[0x10] = CONCAT44(v98,v97);
    *a0 = v34;
    a0[1] = v83;
    *(long *)&a0[2] = CONCAT44(v85,v84);
    *(long *)&a0[4] = CONCAT44(v87,v86);
    *(long *)&a0[6] = CONCAT44(v88,v40);
    *(long *)&a0[8] = CONCAT44(v90,v89);
    goto label_105ea3cfc;
  }
  v65 = v83;
  v6 = CONCAT44(v85,v84);
  v72 = ((char (**)[16])a2)[10];
  v34 = (unsigned int)v64;
  v26 = v34;
  v83 = (unsigned long)v64 >> 0x20;
  v27 = v83;
  if ((v6 == 1) && ((((char (*)[16])CONCAT44(v87,v86) != v72 || ((char (*)[16])CONCAT44(v88,v40) != v68)) || (v89 != 1)))) {
    v85 = 1;
    v84 = 0x6d3c274;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v42,0x10935cc27,&v34);
    v57 = v42;
label_105ea3ef4:
    v69 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v57);
    *a0 = 10;
    *(long *)&a0[2] = v69;
    goto label_105ea3cfc;
  }
  v34 = v61;
  v83 = v65;
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE42prepared_history_replication_pack_metadataB9_(&v34,a1,v69);
  v33 = (char (*)[16])CONCAT44(v88,v40);
  v15 = (char (*)[16])CONCAT35(v92,v91);
  v16 = CONCAT35(v94,v93);
  if ((char)v100 == '\xfe') {
    *(long *)a0 = CONCAT44(v83,v34);
    *(long *)&a0[2] = CONCAT44(v85,v84);
    *(long *)&a0[4] = CONCAT44(v87,v86);
    *(char (**)[16])&a0[6] = v33;
    *(char (**)[16])&a0[8] = (char (*)[16])CONCAT44(v90,v89);
    *(char (**)[16])&a0[10] = v15;
    *(unsigned long *)&a0[0xc] = v16;
    *(char (**)[16])&a0[0xe] = (char (*)[16])CONCAT35(v96,v95);
    *(long *)&a0[0x10] = CONCAT44(v98,v97);
    goto label_105ea3cfc;
  }
  v82 = (undefined3)((unsigned long)v100 >> 0x28);
  v81 = *(unsigned int *)((char *)&v100 + 1);
  if ((char)v100 != '\xff') { // branch-flip
    if (((((CONCAT44(v87,v86) != v71) || (v33 != v67)) || (((char (*)[16])CONCAT44(v90,v89) != v68 || ((v60 = &((unsigned long *)a2)[8], v15 != (char (*)[16])*v60 || (v16 != ((unsigned long *)a2)[9])))))) || ((char (*)[16])CONCAT35(v96,v95) != v72)) || (CONCAT44(v85,v84) != ((long *)a2)[4] || CONCAT44(v83,v34) != ((long *)a2)[3])) {
label_105ea3c50:
      if (v6 != 1) {
        if (v33 != v67) { // branch-flip
          v60 = (unsigned long *)&v40;
          v121 = 1;
          v120 = 0x6d3c274;
          v59 = 0x10935cdb7;
          v57 = v41;
          v63 = v41;
        }
        else {
          v59 = 0x10935cde7;
          v57 = v36;
          v63 = v36;
          v60 = v64;
          v64 = (unsigned long *)CONCAT44(v119,v118);
        }
        v119 = (unsigned int)((unsigned long)v64 >> 0x20);
        v118 = SUB84(v64,0);
        v115 = (unsigned long)v60 >> 0x20;
        v38 = (unsigned int)v60;
        v117 = 1;
        v116 = 0x6d3c274;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v63,v59,&v38);
        goto label_105ea3ef4;
      }
      goto label_105ea3c58;
    }
    v2 = ((char *)a2)[0x68];
    if ((char)v100 != '\x02') { // branch-flip
      if ((((char)v100 != v2) || (CONCAT44(v98,v97) != ((long *)a2)[0xb])) || (v99 != ((char (**)[16])a2)[0xc])) goto label_105ea3c50;
    }
    else if (v2 != '\x02') goto label_105ea3c50;
    __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE53prepared_history_replication_delta_batch_ids_metadataB9_(&v34,a1,v69);
    if (v34 == 0xffffffff) {
      v79 = CONCAT44(v85,v84);
      v33 = (char (*)[16])CONCAT44(v87,v86);
      if (((char (*)[16])CONCAT44(v88,v40) != v68) || (v59 = ((unsigned long *)a2)[1], !(__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtB5_14SlicePartialEqBC_E17equal_same_lengthBG_(v33,v59,v68) & 1))) {
        v85 = 1;
        v84 = 0x6d3c274;
        v34 = v26;
        v83 = v27;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v48,0x10935cd67,&v34);
        v69 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v48);
        *a0 = 10;
        *(long *)&a0[2] = v69;
label_105ea3c48:
        v80 = v33;
        goto label_105ea3e14;
      }
      __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE48validate_history_replication_archive_batch_nodesB9_(&v34,a1,v69,v67,v33,v68,0);
      if (v34 != 0xffffffff) {
        *(long *)&a0[8] = CONCAT44(v90,v89);
        *(long *)&a0[10] = CONCAT35(v92,v91);
        *(long *)&a0[0xc] = CONCAT35(v94,v93);
        *(long *)&a0[0xe] = CONCAT35(v96,v95);
        *(long *)&a0[0x10] = CONCAT44(v98,v97);
        *(unsigned int *)&v7[4] = v85;
        *(unsigned int *)v7 = v84;
        *(unsigned int *)&v7[8] = v86;
        *(unsigned int *)&v7[0xc] = v87;
        *(char (*)[16])&a0[2] = *(unsigned __int128 *)v7;
        *(long *)&a0[6] = CONCAT44(v88,v40);
        *a0 = v34;
        a0[1] = v83;
        goto label_105ea3c48;
      }
      v78 = CONCAT44(v85,v84);
      v80 = (char (*)[16])CONCAT44(v87,v86);
      v14 = CONCAT44(v88,v40);
      __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&v34,a1,v69);
      v61 = v83;
      v77 = v80;
      if (v34 != 0xffffffff) {
        *(unsigned long *)((long)a0 + 0x15) = CONCAT17((char)v88,CONCAT43(v40,SUB43(v87,1)));
        *(unsigned long *)((long)a0 + 0x1d) = CONCAT17((char)v90,CONCAT43(v89,SUB43(v88,1)));
        *(unsigned long *)((long)a0 + 0x25) = CONCAT53(v91,SUB43(v90,1));
        *(unsigned long *)((long)a0 + 0x2d) = CONCAT53(v93,v92);
        *(unsigned long *)((long)a0 + 0x35) = CONCAT53(v95,v94);
        *(unsigned long *)((long)a0 + 0x3d) = CONCAT17((char)v98,CONCAT43(v97,v96));
        a0[0x11] = v98;
        *(unsigned int *)&v5[3] = v84;
        memcpy(&v5,(char *)&v83 + 1,3);
        *(unsigned int *)&v5[7] = v85;
        *(unsigned int *)&v5[0xb] = v86;
        v5[0xf] = (char)v87;
        *(char (*)[16])((long)a0 + 5) = *(unsigned __int128 *)v5;
        *a0 = v34;
        *(char *)&a0[1] = (char)v83;
        goto label_105ea3dfc;
      }
      v75 = v83 & 0xff;
      if (v83 & 1) { // branch-flip
        __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE36history_delta_run_envelope_locationsB9_(&v34,a1,&v35[2],v33,v68);
        if (v34 != 0xffffffff) {
          *(long *)&a0[8] = CONCAT44(v90,v89);
          *(long *)&a0[10] = CONCAT35(v92,v91);
          *(long *)&a0[0xc] = CONCAT35(v94,v93);
          *(long *)&a0[0xe] = CONCAT35(v96,v95);
          *(long *)&a0[0x10] = CONCAT44(v98,v97);
          *(unsigned int *)&v9[4] = v85;
          *(unsigned int *)v9 = v84;
          *(unsigned int *)&v9[8] = v86;
          *(unsigned int *)&v9[0xc] = v87;
          *(char (*)[16])&a0[2] = *(unsigned __int128 *)v9;
          *(long *)&a0[6] = CONCAT44(v88,v40);
          *a0 = v34;
          a0[1] = v83;
          goto label_105ea3dfc;
        }
        v73 = CONCAT44(v85,v84);
        v74 = (char (*)[16])CONCAT44(v87,v86);
        v58 = CONCAT44(v88,v40);
      }
      else {
        v74 = v80;
        v58 = v14;
      }
      __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend39encode_history_replication_delta_ranges(&v34,v74,v58);
      if (v34 != 0xffffffff) {
        v118 = v87;
        v120 = v88;
        v119 = v40;
        v115 = v84;
        v38 = v83;
        v117 = v86;
        v116 = v85;
        *(long *)&a0[8] = CONCAT44(v90,v89);
        *(long *)&a0[10] = CONCAT35(v92,v91);
        *(long *)&a0[0xc] = CONCAT35(v94,v93);
        *(long *)&a0[0xe] = CONCAT35(v96,v95);
        *(long *)&a0[0x10] = CONCAT44(v98,v97);
        *(unsigned long *)&a0[1] = CONCAT44(v84,v83);
        *(unsigned long *)&a0[3] = CONCAT44(v86,v85);
        *(unsigned int *)&v20[4] = v87;
        *(unsigned int *)v20 = v86;
        *(unsigned int *)&v20[8] = v40;
        *(unsigned int *)&v20[0xc] = v88;
        *(char (*)[16])&a0[4] = *(unsigned __int128 *)v20;
        *a0 = v34;
        v80 = v33;
        goto label_105ea3fd0;
      }
      *(unsigned int *)&v10[0][8] = v86;
      *(unsigned long *)v10[0] = CONCAT44(v85,v84);
      *(unsigned int *)&v10[0][0xc] = v87;
      if (v6 != 1) {
        v140 = (char (*)[16])v35[0xe];
        v49 = (char (*)[16])0x1;
        v43 = (char *)0x1091ebf89;
        v110 = (char *)0x1e;
        if (v71 < 0) goto label_105ea4b30;
        v54 = (char *)0x1;
        v43 = (char *)0x1091eb7b4;
        v110 = (char *)0x21;
        v143 = v71; // branch-flip
        if (0 <= (long)v67) {
          v53 = (char **)0x1;
          v43 = (char *)0x1091efc76;
          v110 = (char *)0x2c;
          v138 = (void *)v67;
          if (0 <= (long)v72) {
            v1 = NULL;
            if (CONCAT44(v85,v84) != -1)
              v1 = v10;
            v44[0] = 0;
            v117 = (unsigned long)v44[1] >> 0x20;
            v116 = (unsigned int)v44[1];
            v115 = 0;
            v38 = 0;
            v121 = SUB164(((unsigned __int128 *)&v44)[1],0xc);
            v120 = SUB164(((unsigned __int128 *)&v44)[1],8);
            v119 = SUB164(((unsigned __int128 *)&v44)[1],4);
            v118 = (unsigned int)((unsigned __int128 *)&v44)[1];
            __RINvMNtCs8Mbv00yxnRz_4core6optionINtB3_6OptionRNtNtCshxvaOLs88l5_5alloc6string6StringE6map_orNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueNCNvXsd_NtB1x_7backendINtB2D_20SqliteStorageBackendNtNtB1x_19rusqlite_connection18RusqliteConnectionENtB2D_14StorageBackend36acknowledge_history_replication_pack0EB1z_(&v43,v1,&v38);
            __RINvMNtCs8Mbv00yxnRz_4core6optionINtB3_6OptionRNtNtCshxvaOLs88l5_5alloc6string6StringE6map_orNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueNCNvXsd_NtB1x_7backendINtB2D_20SqliteStorageBackendNtNtB1x_19rusqlite_connection18RusqliteConnectionENtB2D_14StorageBackend36acknowledge_history_replication_packs_0EB1z_(&v38,v1,v44);
            v83 = (unsigned long)v49 >> 0x20;
            v34 = (unsigned int)v49;
            v85 = (unsigned long)v140 >> 0x20;
            v84 = (unsigned int)v140;
            v87 = (unsigned int)((unsigned long)v141 >> 0x20);
            v86 = (unsigned int)v141;
            v88 = (unsigned int)((unsigned long)v142 >> 0x20);
            v40 = SUB84(v142,0);
            v90 = (unsigned int)((unsigned long)v54 >> 0x20);
            v89 = (int)v54;
            v92 = (undefined3)((unsigned long)v143 >> 0x28);
            v91 = (undefined5)v143;
            v94 = SUB163(*(unsigned __int128 *)v144,5);
            v93 = SUB165(*(unsigned __int128 *)v144,0);
            v96 = SUB163(*(unsigned __int128 *)v144,0xd);
            v95 = SUB165(*(unsigned __int128 *)v144,8);
            v98 = (unsigned long)v53 >> 0x20;
            v97 = SUB84(v53,0);
            v99 = (char (*)[16])v138;
            v100 = *(unsigned long *)v22;
            v101 = v51;
            v102 = 1;
            v104 = 1;
            v106 = 1;
            v107 = 1;
            v108 = v43;
            v109 = v110;
            *(unsigned int *)&v18[4] = v115;
            *(unsigned int *)v18 = v38;
            *(unsigned int *)&v18[8] = v116;
            *(unsigned int *)&v18[0xc] = v117;
            *(unsigned int *)&v21[4] = v119;
            *(unsigned int *)v21 = v118;
            *(unsigned int *)&v21[8] = v120;
            *(unsigned int *)&v21[0xc] = v121;
            v103 = v72;
            v105 = v68;
            *(unsigned __int128 *)v7 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f8e1c,0x10b,&v34,8);
            if (SUB168(*(unsigned __int128 *)v7,0) & 1) {
              *a0 = 10;
              *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v7,8);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v34,8);
              v80 = v33;
              goto label_105ea4be8;
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v34,8);
            goto label_105ea41e0;
          }
          v115 = (unsigned long)&v43 >> 0x20;
          v38 = (unsigned int)&v43;
          v117 = 1;
          v116 = 0x62ff84c;
          v69 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v38);
          *a0 = 10;
          *(long *)&a0[2] = v69;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v53);
        }
        else {
          v115 = (unsigned long)&v43 >> 0x20;
          v38 = (unsigned int)&v43;
          v117 = 1;
          v116 = 0x62ff84c;
          v69 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v38);
          *a0 = 10;
          *(long *)&a0[2] = v69;
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v54);
        v80 = v33;
        goto label_105ea4bd8;
      }
      v115 = 1;
      v38 = 0x91eb7b4;
      v117 = 0;
      v116 = 0x21;
      if ((long)v67 <= -1) {
        v83 = (unsigned long)&v38 >> 0x20;
        v34 = (unsigned int)&v38;
        v85 = 1;
        v84 = 0x62ff84c;
        v69 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v34);
        *a0 = 10;
        *(long *)&a0[2] = v69;
        v80 = v33;
        goto label_105ea4be8;
      }
label_105ea41e0:
      v29 = v85;
      v65 = v84;
      v84 = (unsigned int)v67;
      v28 = v84;
      v85 = (unsigned long)v67 >> 0x20;
      v30 = v85;
      v84 = v65;
      v85 = v29;
      if (!(v61 & 1)) {
        v72 = v80;
        do {
          if ((v72 == (char (*)[16])((long)v80 + v14 * 0x28)) || (*(long *)*v72 == 2)) {
            if (v78)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v78 * 0x28,8);
            goto label_105ea44e8;
          }
          v99 = *(char (**)[16])v72[1];
          v103 = *(char (**)[16])&v72[1][8];
          v83 = 0;
          v34 = 1;
          v90 = 0;
          v89 = 1;
          v92 = (undefined3)((unsigned long)v35[0xe] >> 0x28);
          v91 = (undefined5)v35[0xe];
          v98 = 0;
          v97 = 1;
          v102 = 1;
          v104 = 1;
          v84 = v28;
          v85 = v30;
          v105 = v67;
          *(unsigned __int128 *)v7 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f9087,0x197,&v34,5);
          if (SUB168(*(unsigned __int128 *)v7,0) & 1) {
            *a0 = 10;
            *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v7,8);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v34,5);
            goto label_105ea44b4;
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v34,5);
          v72 = (char (*)[16])&v72[2][8];
        } while (SUB168(*(unsigned __int128 *)v7,8) == 1);
        v85 = 1;
        v84 = 0x6d3c274;
        v34 = v26;
        v83 = v27;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v45,0x10935ccad,&v34);
        v69 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v45);
        *a0 = 10;
        *(long *)&a0[2] = v69;
label_105ea44b4:
        if (v78)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v78 * 0x28,8);
        v65 = 0;
        v80 = v33;
label_105ea4544:
        if (1 <= *(unsigned long *)v10[0])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v10[0][8],*(unsigned long *)v10[0],1);
        if ((v75 & 1) && (v73))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v73 * 0x28,8);
        if (v65 & v78 != 0) goto label_105ea3e00;
        goto label_105ea3e14;
      }
      *(unsigned __int128 *)v7 = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtCs8Mbv00yxnRz_4core4cell4CellTyyEEE4withNCNvMNtNtBa_4hash6randomNtB1I_11RandomState3new0B21_ECs3D23YHuNlAj_7deltadb(0x10993c130);
      v114 = SUB168(*(unsigned __int128 *)v7,8);
      v113 = SUB168(*(unsigned __int128 *)v7,0);
      v110 = SUB168(dat_10993c138,8);
      v43 = SUB168(dat_10993c138,0);
      v112 = SUB168(dat_10993c148,8);
      v111 = SUB168(dat_10993c148,0);
      v115 = (unsigned long)(a1 + 0x88) >> 0x20;
      v38 = a1 + 0x88;
      v117 = 1;
      v116 = 0x993e048;
      v119 = (unsigned int)((unsigned long)&v35[2] >> 0x20);
      v118 = SUB84(&v35[2],0);
      v121 = 0;
      v120 = 0;
      v132 = 0;
      v124 = 0;
      v123 = 0;
      v127 = 0;
      v126 = 0;
      v129 = 0;
      v128 = 0;
      v131 = 0;
      v130 = 0;
      v71 = __RINvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB5_9RunReader8prefetchINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB1m_5slice4iter4IterNtNtB9_7history12DeltaBatchIdENCNvXsd_NtB7_7backendINtB34_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB34_14StorageBackend36acknowledge_history_replication_packs0_0EEB9_(&v38,v33,&v33[(long)v68 * 2]);
      if (v71) {
label_105ea4268:
        *a0 = 10;
        *(long *)&a0[2] = v71;
label_105ea4274:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v38);
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v43);
        v65 = 1;
        v80 = v33;
        goto label_105ea4544;
      }
      if (v68) {
        v76 = (long)v68 << 5;
        v72 = v33;
        do {
          v46 = *(long *)*v72;
          v133 = *(unsigned long *)&(*v72)[8];
          *(unsigned __int128 *)v7 = v72[1];
          *(unsigned __int128 *)v5 = *v72;
          v137 = SUB163(*(unsigned __int128 *)v7,0xd);
          v136 = SUB165(*(unsigned __int128 *)v7,8);
          v135 = SUB163(*(unsigned __int128 *)v7,5);
          v134 = SUB165(*(unsigned __int128 *)v7,0);
          v85 = SUB164(*(unsigned __int128 *)v5,0xc);
          v84 = SUB164(*(unsigned __int128 *)v5,8);
          v83 = SUB164(*(unsigned __int128 *)v5,4);
          v34 = SUB164(*(unsigned __int128 *)v5,0);
          *(unsigned __int128 *)v7 = v72[1];
          v88 = SUB164(*(unsigned __int128 *)v7,0xc);
          v40 = SUB164(*(unsigned __int128 *)v7,8);
          v87 = SUB164(*(unsigned __int128 *)v7,4);
          v86 = SUB164(*(unsigned __int128 *)v7,0);
          *(unsigned __int128 *)v7 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader10owning_run(&v38,&v34);
          v71 = SUB168(*(unsigned __int128 *)v7,8);
          if (SUB168(*(unsigned __int128 *)v7,0) & 1) {
            *a0 = 10;
            *(long *)&a0[2] = v71;
            goto label_105ea4274;
          }
          if (!v71) {
            __RNCNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionENtB7_14StorageBackend36acknowledge_history_replication_packs1_0Bb_(&v34);
            *(long *)&a0[4] = CONCAT44(v87,v86);
            *(long *)&a0[6] = CONCAT44(v88,v40);
            *(long *)&a0[8] = CONCAT44(v90,v89);
            *(long *)&a0[10] = CONCAT35(v92,v91);
            *(long *)&a0[0xc] = CONCAT35(v94,v93);
            *(long *)&a0[0xe] = CONCAT35(v96,v95);
            *(long *)&a0[0x10] = CONCAT44(v98,v97);
            *(long *)a0 = CONCAT44(v83,v34);
            *(long *)&a0[2] = CONCAT44(v85,v84);
            goto label_105ea4274;
          }
          *(unsigned __int128 *)v7 = __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB2_9StoredRun5start(v71);
          if (SUB168(*(unsigned __int128 *)v7,0) & 1) {
            *a0 = 10;
            *(char (**)[16])&a0[2] = SUB168(*(unsigned __int128 *)v7,8);
            goto label_105ea4274;
          }
          v84 = (unsigned int)v134;
          v83 = (unsigned long)v133 >> 0x20;
          v34 = v133;
          *(char *)&v87 = (char)((undefined5)v136 >> 0x20);
          v86 = (unsigned int)v136;
          v85 = CONCAT31(v135,(char)((undefined5)v134 >> 0x20));
          v88 = SUB164(*(unsigned __int128 *)v7,0xc);
          v40 = SUB164(*(unsigned __int128 *)v7,8);
          if (!(__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdxEuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBS_(&v43,&v34) & 1)) {
            v25 = v35;
            __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_16HistoryInterning15encode_delta_id(&v34,&v35[2],&v46);
            if (!(v34 & 1)) {
              __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993f810);
              v80 = v33;
              goto label_105ea4bfc;
            }
            v99 = (char (*)[16])CONCAT44(v85,v84);
            v83 = 0;
            v34 = 1;
            v90 = 0;
            v89 = 1;
            v92 = (undefined3)((unsigned long)v25[0xe] >> 0x28);
            v91 = (undefined5)v25[0xe];
            v98 = 0;
            v97 = 1;
            v102 = 1;
            v104 = 1;
            v84 = v28;
            v85 = v30;
            v103 = SUB168(*(unsigned __int128 *)v7,8);
            v105 = v67;
            *(unsigned __int128 *)v7 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f8f27,0x160,&v34,5);
            if (SUB168(*(unsigned __int128 *)v7,0) & 1) {
              *a0 = 10;
              *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v7,8);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v34,5);
              goto label_105ea4274;
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v34,5);
            if (SUB168(*(unsigned __int128 *)v7,8) != 1) {
              v85 = 1;
              v84 = 0x6d3c274;
              v34 = v26;
              v83 = v27;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v47,0x10935cc75,&v34);
              v71 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v47);
              goto label_105ea4268;
            }
          }
          v72 = &v72[2];
          v76 -= 0x20;
        } while (v76);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v38);
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v43);
label_105ea44e8:
      __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE48validate_history_replication_archive_batch_nodesB9_(&v34,a1,v69,v67,v33,v68,1);
      v65 = v75;
      if (v34 != 0xffffffff) {
        *(unsigned int *)&v11[4] = v85;
        *(unsigned int *)v11 = v84;
        *(unsigned int *)&v11[8] = v86;
        *(unsigned int *)&v11[0xc] = v87;
        *(long *)&a0[8] = CONCAT44(v90,v89);
        *(long *)&a0[10] = CONCAT35(v92,v91);
        *(long *)&a0[0xc] = CONCAT35(v94,v93);
        *(long *)&a0[0xe] = CONCAT35(v96,v95);
        *(long *)&a0[0x10] = CONCAT44(v98,v97);
        *(char (*)[16])&a0[2] = *(unsigned __int128 *)v11;
        *(long *)&a0[6] = CONCAT44(v88,v40);
        *a0 = v34;
        a0[1] = v83;
        v80 = v33;
        goto label_105ea4544;
      }
      if (CONCAT44(v85,v84))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v87,v86),CONCAT44(v85,v84) * 0x28,8);
      if (v2 != '\x02') {
        __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend38history_replication_entry_range_bounds(&v34,(long)a2 + 0x58);
        v28 = v85;
        if (v34 == 0xffffffff) {
          v59 = CONCAT44(v85,v84);
          v99 = (char (*)[16])CONCAT44(v87,v86);
          v83 = 0;
          v34 = 1;
          v85 = (unsigned long)v35[0xe] >> 0x20;
          v84 = v35[0xe];
          v90 = 0;
          v89 = 1;
          v92 = (undefined3)(v28 >> 8);
          v91 = (undefined5)v59;
          v98 = 0;
          v97 = 1;
          v102 = 1;
          v103 = v67;
          __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v38,a1 + 0x88,0x1091f921e,0xf9,&v34,4,1);
          v17 = (char **)CONCAT44(v115,v38);
          v1 = (char (*)[16])CONCAT44(v117,v116);
          if (v17 == (char **)0xffffffffffffffff) {
            *a0 = 10;
            *(char (**)[16])&a0[2] = v1;
            v80 = v33;
            goto label_105ea4b10;
          }
          v69 = CONCAT44(v119,v118);
          *(unsigned int *)&v22[8] = v120;
          *(unsigned long *)v22 = (char[8])v69;
          *(unsigned int *)&v22[0xc] = v121;
          v139 = v122;
          v70 = (char (*)[16])((long)v1 + v69 * 0x28);
          v66 = NULL;
          v53 = v17;
          v138 = (void *)v1;
          v49 = v1;
          v140 = v1;
          v141 = v17;
          v142 = v70;
          if (v69) {
            do {
              v72 = (char (*)[16])&v1[2][8];
              v54 = *(char **)&(*v1)[8];
              v143 = *(long *)v1[1];
              *(unsigned __int128 *)v144 = *(char (*)[16])&v1[1][8];
              if (*(char **)*v1 == (char *)0xffffffffffffffff) goto label_105ea47dc;
              v113 = SUB168(*(unsigned __int128 *)v144,8);
              v112 = SUB168(*(unsigned __int128 *)v144,0);
              v43 = *(char **)*v1;
              v110 = v54;
              v111 = v143;
              *(unsigned __int128 *)v7 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v43,(char *)0x1091efd90,0x16);
              if (SUB168(*(unsigned __int128 *)v7,0) & 1) {
                *a0 = 10;
                *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v7,8);
                v140 = v72;
                goto label_105ea4ae0;
              }
              __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v38,SUB168(*(unsigned __int128 *)v7,8),0x1091f95e2,0x25);
              if (v38 != 0xffffffff) {
                *(long *)&a0[4] = CONCAT44(v119,v118);
                *(long *)&a0[6] = CONCAT44(v121,v120);
                *(long *)&a0[8] = v122;
                *(long *)&a0[10] = v123;
                *(unsigned long *)&v24[8] = v125;
                *(unsigned long *)v24 = v124;
                *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v24;
                *(long *)&a0[0x10] = v126;
                *a0 = v38;
                a0[1] = v115;
                *(long *)&a0[2] = CONCAT44(v117,v116);
                v140 = v72;
                goto label_105ea4ae0;
              }
              v55 = CARRY8(CONCAT44(v117,v116),(unsigned long)v66);
              v66 = (char (*)[16])&(*v66)[CONCAT44(v117,v116)];
              if (v55) goto label_105ea4c08;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v43);
              v1 = v72;
            } while (v72 != v70);
            v72 = v70;
label_105ea47dc:
            v140 = v72;
          }
          __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB12_(&v49);
          *(unsigned __int128 *)v7 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f9317,0xc9,&v34,4);
          v72 = SUB168(*(unsigned __int128 *)v7,8);
          if (SUB168(*(unsigned __int128 *)v7,0) == 1) {
            *a0 = 10;
            *(char (**)[16])&a0[2] = v72;
            v80 = v33;
            goto label_105ea4af0;
          }
          v69 = *v51;
          *v51 = v69 + -1;
          if (!(v69 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v51);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v34,4);
          v49 = v72;
          if (v72 != v15) goto label_105ea49c0;
          goto label_105ea45d8;
        }
        *(long *)&a0[6] = CONCAT44(v88,v40);
        *(long *)&a0[8] = CONCAT44(v90,v89);
        *(long *)&a0[10] = CONCAT35(v92,v91);
        *(long *)&a0[0xc] = CONCAT35(v94,v93);
        *(long *)&a0[0xe] = CONCAT35(v96,v95);
        *(long *)&a0[0x10] = CONCAT44(v98,v97);
        *(unsigned int *)&v12[4] = v85;
        *(unsigned int *)v12 = v84;
        *(unsigned int *)&v12[8] = v86;
        *(unsigned int *)&v12[0xc] = v87;
        *a0 = v34;
        a0[1] = v83;
        *(char (*)[16])&a0[2] = *(unsigned __int128 *)v12;
        v80 = v33;
        goto label_105ea4544;
      }
      v66 = NULL;
      v49 = NULL;
      if (v15) {
label_105ea49c0:
        v85 = 1;
        v84 = 0x6d3c274;
        v87 = (unsigned int)((unsigned long)&v49 >> 0x20);
        v86 = (unsigned int)&v49;
        v88 = 1;
        v40 = 0x6d3c274;
        v90 = (unsigned int)((unsigned long)v60 >> 0x20);
        v89 = (int)v60;
        v92 = 0;
        v91 = 0x106d3c274;
        v34 = v26;
        v83 = v27;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v52,0x10935cd23,&v34);
        v84 = SUB84(*(unsigned long *)v52,4);
        v83 = (unsigned int)*(unsigned long *)v52;
        v86 = SUB84(*(unsigned long *)&v52[8],4);
        v85 = (unsigned int)*(unsigned long *)&v52[8];
        v40 = SUB84(*(unsigned long *)&v52[0x10],4);
        v87 = (unsigned int)*(unsigned long *)&v52[0x10];
        v61 = 2;
label_105ea4a08:
        *a0 = v61;
        *(unsigned long *)&a0[1] = CONCAT44(v83,v34);
        *(unsigned long *)&a0[3] = CONCAT44(v85,v84);
        *(unsigned int *)&v13[4] = v86;
        *(unsigned int *)v13 = v85;
        *(unsigned int *)&v13[8] = v87;
        *(unsigned int *)&v13[0xc] = v40;
        *(char (*)[16])&a0[4] = *(unsigned __int128 *)v13;
        v80 = v33;
        goto label_105ea4544;
      }
label_105ea45d8:
      v57 = &(*v15)[v16];
      if (CARRY8(v16,(unsigned long)v15)) {
        v69 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091e34fe,0x33);
label_105ea4c3c:
        *a0 = 10;
        *(long *)&a0[2] = v69;
        v80 = v33;
        goto label_105ea4544;
      }
      v83 = 0;
      v34 = 1;
      v85 = (unsigned long)v35[0xe] >> 0x20;
      v84 = v35[0xe];
      v90 = 0;
      v89 = 1;
      v92 = (undefined3)((unsigned long)v67 >> 0x28);
      v91 = SUB85(v67,0);
      *(unsigned __int128 *)v7 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f93e0,0x60,&v34,2);
      if (SUB168(*(unsigned __int128 *)v7,0) & 1) {
        *a0 = 10;
        *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v7,8);
        v59 = 2;
        v80 = v33;
        goto label_105ea4b18;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v34,2);
      if (SUB168(*(unsigned __int128 *)v7,8) != 1) {
        v85 = 1;
        v84 = 0x6d3c274;
        v34 = v26;
        v83 = v27;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v50,0x10935ccf2,&v34);
        v84 = SUB84(*(unsigned long *)v50,4);
        v83 = (unsigned int)*(unsigned long *)v50;
        v86 = SUB84(*(unsigned long *)&v50[8],4);
        v85 = (unsigned int)*(unsigned long *)&v50[8];
        v40 = SUB84(*(unsigned long *)&v50[0x10],4);
        v87 = (unsigned int)*(unsigned long *)&v50[0x10];
        v61 = 8;
        goto label_105ea4a08;
      }
      v53 = &dat_1091f9440;
      v138 = (void *)0x28;
      if ((long)v57 < 0) {
        v115 = (unsigned long)&v53 >> 0x20;
        v38 = (unsigned int)&v53;
        v117 = 1;
        v116 = 0x62ff84c;
        v69 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v38);
        goto label_105ea4c3c;
      }
      v43 = (char *)0x1;
      v115 = 0;
      v38 = 1;
      v54 = &dat_1091f9468;
      v143 = 0x2e;
      v110 = v57;
      v116 = v31;
      v117 = v32;
      if ((long)v66 < 0) {
        v53 = &v54;
        v138 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        v69 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v53);
        *a0 = 10;
        *(long *)&a0[2] = v69;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v38);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v43);
        v80 = v33;
        goto label_105ea4544;
      }
      v103 = (char (*)[16])v35[0xe];
      v83 = 0;
      v34 = 1;
      v85 = (unsigned long)v57 >> 0x20;
      v84 = (unsigned int)v57;
      v87 = (unsigned int)((unsigned long)v111 >> 0x20);
      v86 = v111;
      v88 = (unsigned int)((unsigned long)v112 >> 0x20);
      v40 = (unsigned int)v112;
      *(unsigned int *)&v19[8] = v31;
      *(unsigned long *)v19 = 1;
      *(unsigned int *)&v19[0xc] = v32;
      *(unsigned int *)&v23[8] = v120;
      *(unsigned long *)v23 = CONCAT44(v119,v118);
      *(unsigned int *)&v23[0xc] = v121;
      v92 = (undefined3)((unsigned long)v68 >> 0x28);
      v91 = SUB165(*(unsigned __int128 *)v19,8);
      v90 = 0;
      v89 = 1;
      v96 = (undefined3)((unsigned int)v121 >> 8);
      v95 = SUB165(*(unsigned __int128 *)v23,8);
      v94 = (undefined3)((unsigned int)v119 >> 8);
      v93 = (undefined5)CONCAT44(v119,v118);
      v98 = 0;
      v97 = 1;
      v102 = 1;
      v99 = v66;
      *(unsigned __int128 *)v7 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f9496,0x14c,&v34,4);
      if (SUB168(*(unsigned __int128 *)v7,0) == 1) {
        *a0 = 10;
        *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v7,8);
        v80 = v33;
        goto label_105ea4b10;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v34,4);
      *(char (**)[16])&a0[6] = v33;
      *(char (**)[16])&a0[8] = v68;
      a0[2] = 0;
      a0[3] = 0;
      *(long *)&a0[4] = v79;
      *(char (**)[16])&a0[10] = v67;
      *a0 = 0xffffffff;
      if (1 <= *(unsigned long *)v10[0])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v10[0][8],*(unsigned long *)v10[0],1);
      if (!(v61 & 1)) goto label_105ea3cfc;
      if (v73)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74,v73 * 0x28,8);
      if (!v78) goto label_105ea3cfc;
      v69 = v78 * 0x28;
      goto label_105ea3e20;
    }
  }
  else {
    if (v6 != 1) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v56 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2f,1);
      if (v56) {
        *v56 = dat_1091df23f;
        v56[1] = dat_1091df247;
        v56[2] = dat_1091df24f;
        v56[3] = CONCAT17(dat_1091df25e,dat_1091df257);
        memcpy(&v3[1],&dat_1091df25f,0xf);
        v3[0] = dat_1091df25e;
        *(char (*)[16])((long)v56 + 0x1f) = *(unsigned __int128 *)v3;
        *a0 = 8;
        v69 = 0x2f;
        goto label_105ea3a30;
      }
label_105ea4bfc:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2f);
      v33 = v80;
label_105ea4c08:
      v80 = v33;
      v140 = v72;
      v69 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091e34c5,0x39);
      *a0 = 10;
      *(long *)&a0[2] = v69;
      v33 = v80;
label_105ea4ae0:
      v80 = v33;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v43);
      __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB12_(&v49);
label_105ea4af0:
      v69 = *v51;
      *v51 = v69 + -1;
      if (!(v69 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v51);
label_105ea4b10:
      v59 = 4;
label_105ea4b18:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v34,v59);
      v65 = v75;
      goto label_105ea4544;
    }
label_105ea3c58:
    __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE48validate_history_replication_archive_batch_nodesB9_(&v34,a1,v69,v67,((unsigned long *)a2)[1],v68,1);
    if (v34 == 0xffffffff) {
      if (CONCAT44(v85,v84))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v87,v86),CONCAT44(v85,v84) * 0x28,8);
      __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBJ_(&v34,a2);
      a0[2] = 1;
      a0[3] = 0;
      *(unsigned int *)&v4[4] = v83;
      *(unsigned int *)v4 = v34;
      *(unsigned int *)&v4[8] = v84;
      *(unsigned int *)&v4[0xc] = v85;
      *(char (*)[16])&a0[4] = *(unsigned __int128 *)v4;
      *(long *)&a0[8] = CONCAT44(v87,v86);
      *(char (**)[16])&a0[10] = v67;
      *a0 = 0xffffffff;
      goto label_105ea3cfc;
    }
  }
  *(unsigned int *)&v8[4] = v85;
  *(unsigned int *)v8 = v84;
  *(unsigned int *)&v8[8] = v86;
  *(unsigned int *)&v8[0xc] = v87;
  *(long *)&a0[8] = CONCAT44(v90,v89);
  *(long *)&a0[10] = CONCAT35(v92,v91);
  *(long *)&a0[0xc] = CONCAT35(v94,v93);
  *(long *)&a0[0xe] = CONCAT35(v96,v95);
  *(long *)&a0[0x10] = CONCAT44(v98,v97);
  *(char (*)[16])&a0[2] = *(unsigned __int128 *)v8;
  *(long *)&a0[6] = CONCAT44(v88,v40);
  *a0 = v34;
  a0[1] = v83;
label_105ea3cfc:
  v69 = *v35;
  *v35 = v69 + -1;
  LORelease();
  if (v69 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v35);
    return;
  }
  return;
}
