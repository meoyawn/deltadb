// Generated c pseudocode; not original source.
// Address: 0x105e34ea0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE42prepared_history_replication_pack_metadataB9_(unsigned int *a0,long a1,unsigned long *a2) // return-dupe x2
{
  unsigned long v1; // x8
  char v2 [16]; // q0 | ram 0x1091ed130 | ram 0x1091ed131 | ram 0x1091ed132 | ram 0x1091ed133 | ram 0x1091ed134 | ram 0x1091ed135 | ram 0x1091ed136 | ram 0x1091ed137 | ram 0x1091ed138 | ram 0x1091ed139 | ram 0x1091ed13a | ram 0x1091ed13b | ram 0x1091ed13c | ram 0x1091ed13d | ram 0x1091ed13e | ram 0x1091ed13f
  char v3 [16]; // q0 | stack - 0x1a8 | stack - 0x1d0
  char v4 [16]; // q1 | stack - 0x198 | stack - 0x1a0 | stack - 0x1c0 | x8
  long v5; // x25 | x8
  char v6 [16]; // q0 | stack - 0x10c | stack - 0x110 | stack - 0x114 | stack - 0x118 | stack - 0x11b
  long v7; // stack - 0x100 | x21 | x27
  unsigned long v8; // stack - 0x1e8 | x25 | x8
  long v9; // x24
  long v10; // x26
  char v11 [16]; // q0 | stack - 0x10c | stack - 0x110 | stack - 0x114 | stack - 0x118 | stack - 0x140 | stack - 0xb0 | stack - 0xb4 | stack - 0xb8 | stack - 0xe0
  char v12 [16]; // q0 | stack - 0x108 | stack - 0x10c | stack - 0x114 | stack - 0x150 | x1:x0
  char v13 [8]; // q0 | stack - 0x104 | stack - 0x108 | stack - 0x178
  char v14 [16]; // q0 | stack - 0x100 | stack - 0xf3 | stack - 0xf8 | stack - 0xfb
  char v15 [16]; // q0 | stack - 0xe3 | stack - 0xe8 | stack - 0xeb | stack - 0xf0
  char v16 [16]; // q0 | stack - 0xe3 | stack - 0xe8 | stack - 0xeb | stack - 0xf0 | x1:x0
  char v17 [16]; // q1 | stack - 0xe3 | stack - 0xe8 | stack - 0xeb | stack - 0xf0
  char v18 [16]; // q2 | stack - 0xd8 | stack - 0xdc | stack - 0xe0
  char v19 [16]; // q0 | stack - 0x104 | stack - 0x108 | stack - 0x10c | stack - 0x110 | stack - 0xa8 | stack - 0xac | stack - 0xb0 | stack - 0xb4
  unsigned long v20; // x20
  unsigned int v21; // stack - 0x114
  unsigned int v22; // stack - 0xb8
  unsigned int v23; // stack - 0xb4
  unsigned int v24; // stack - 0x120 | w25 | w8 | w9
  char **v25; // d0 | stack - 0xc0 | w8 | w9 | x1 | x8
  long *v26 [2]; // stack - 0x170 | x8
  long v27; // stack - 0x188 | x8 | x9
  long v28; // stack - 0x1d8 | x22 | x8
  char *v29; // d0 | stack - 0x1b0
  unsigned int v30; // stack - 0x118
  long *v31; // stack - 0x1e0 | x8
  unsigned int v32; // stack - 0x10c | stack - 0xb0
  long v33; // stack - 0x108 | stack - 0x160 | x1 | x22
  char v34 [8]; // d0 | stack - 0x11c | stack - 0x158
  unsigned long v35; // d1 | x0 | x10
  unsigned int v36; // stack - 0x120 | stack - 0xc0 | w8
  unsigned int v37; // stack - 0x11c | stack - 0x120 | stack - 0xbc | w25 | w9
  long v38; // stack - 0x108 | stack - 0x160 | stack - 0x178 | stack - 0xe8 | tmp_ldxn | x1 | x22 | x23 | x8 | x9
  char (*v39)[16]; // x0 | x10
  unsigned long v40; // stack - 0x100 | stack - 0xf8 | x21 | x27
  long v41; // stack - 0x108 | stack - 0x160 | stack - 0x1d8 | x1 | x22
  unsigned long v42; // q1
  unsigned long v43; // q0 | stack - 0x1a8
  unsigned long v44; // d0 | stack - 0x1a0
  unsigned long v45; // q0 | stack - 0x198
  char (*v46)[16]; // stack - 0x180 | x8
  unsigned long v47; // q0 | stack - 0x114 | stack - 0x150
  unsigned long v48; // stack - 0x10c | stack - 0x148 | x8
  unsigned long v49; // stack - 0x130 | x8
  unsigned int v50; // stack - 0x11c | w8 | w9
  unsigned int v51; // stack - 0x114 | stack - 0xb8
  unsigned int v52; // stack - 0x110 | stack - 0xb4 | stack - 0xb8
  unsigned int v53; // stack - 0x10c | stack - 0xb0 | stack - 0xb4
  unsigned int v54; // stack - 0x108 | stack - 0xac
  unsigned int v55; // stack - 0x104 | stack - 0xa8
  undefined5 v56; // stack - 0x100
  undefined3 v57; // stack - 0xfb
  undefined5 v58; // stack - 0xf8
  undefined3 v59; // stack - 0xf3
  undefined5 v60; // stack - 0xf0
  undefined3 v61; // stack - 0xeb
  undefined5 v62; // stack - 0xe8
  undefined3 v63; // stack - 0xe3
  unsigned int v64; // stack - 0xe0
  unsigned int v65; // stack - 0xdc | w10
  unsigned long v66; // stack - 0xd8
  unsigned long v67; // stack - 0x130 | stack - 0xd0 | x8
  unsigned int v68; // stack - 0x114 | stack - 0xb8
  unsigned int v69; // stack - 0x110 | stack - 0xb4
  unsigned int v70; // stack - 0x108 | stack - 0xac
  unsigned int v71; // stack - 0x104 | stack - 0xa8
  unsigned int v72; // stack - 0xa4
  unsigned long v73; // d1 | stack - 0xa0
  unsigned long v74; // q1 | stack - 0x98
  char v75 [16]; // q0 | stack - 0x90
  unsigned long v76; // stack - 0x80 | x11
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v24);
  if (v24 != 0xffffffff) {
    *(unsigned long *)&a0[4] = CONCAT44(v53,v52);
    *(unsigned long *)&a0[6] = CONCAT44(v55,v54);
    *(unsigned long *)&a0[8] = CONCAT35(v57,v56);
    *(unsigned long *)&a0[10] = CONCAT35(v59,v58);
    *(unsigned long *)&a0[0xc] = CONCAT35(v61,v60);
    *(unsigned long *)&a0[0xe] = CONCAT35(v63,v62);
    *(unsigned long *)&a0[0x10] = CONCAT44(v65,v64);
    *a0 = v24;
    a0[1] = v50;
    *(unsigned long *)&a0[2] = CONCAT44(v51,v30);
    *(char *)&a0[0x14] = 0xfe;
    return;
  }
  v31 = (long *)CONCAT44(v51,v30);
  v25 = (char **)0x1;
  v69 = (unsigned int)((unsigned long)v31[0xe] >> 0x20);
  v68 = (unsigned int)v31[0xe];
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v24,a1 + 0x88,(char *)0x1091ecddf,0x1fa,&v25,1,1);
  v27 = CONCAT44(v50,v24);
  v46 = (char (*)[16])CONCAT44(v51,v30);
  if (v27 == -1) {
    *a0 = 10;
    *(char (**)[16])&a0[2] = v46;
    *(char *)&a0[0x14] = 0xfe;
    if ((char **)0x3 <= v25) {
      if ((v25 != (char **)0x3) && (CONCAT44(v69,v68) == -1)) {
        v38 = *(long *)CONCAT44(v70,v32) + -1;
        *(long *)CONCAT44(v70,v32) = v38;
        if (!v38)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v32);
      }
      else if (CONCAT44(v69,v68))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v70,v32),CONCAT44(v69,v68),1);
    }
    goto label_105e35238;
  }
  v38 = CONCAT44(v53,v52);
  *(unsigned int *)&v13[8] = v54;
  *(unsigned long *)v13 = (char[8])v38;
  *(unsigned int *)&v13[0xc] = v55;
  if (v38) { // branch-flip
    v41 = *(long *)*v46;
    v29 = *(char **)&(*v46)[8];
    v43 = *(unsigned long *)v46[1];
    v44 = *(unsigned long *)&v46[1][8];
    v45 = *(unsigned long *)v46[2];
    v39 = (char (*)[16])((long)v46 + (v38 + -1) * 0x28);
    *(unsigned __int128 *)v16 = *v39;
    v35 = *(unsigned long *)v39[1];
    v42 = *(unsigned long *)&v39[1][8];
    *(unsigned long *)v46[2] = *(unsigned long *)v39[2];
    *v46 = *(unsigned __int128 *)v16;
    *(unsigned long *)v46[1] = v35;
    *(unsigned long *)&v46[1][8] = v42;
    *(unsigned long *)v13 = (char[8])(v38 + -1);
    v38 = *v26[0] + -1;
    *v26[0] = v38;
  }
  else {
    v41 = -1;
    v38 = *v26[0] + -1;
    *v26[0] = v38;
  }
  if (!v38)
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v26);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v27);
  if (v27)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v27 * 0x28,8);
  if (v41 == -1) {
    if ((char **)0x3 <= v25) {
      if ((v25 != (char **)0x3) && (CONCAT44(v69,v68) == -1)) {
        v38 = *(long *)CONCAT44(v70,v32) + -1;
        *(long *)CONCAT44(v70,v32) = v38;
        if (!v38)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v32);
      }
      else if (CONCAT44(v69,v68))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v70,v32),CONCAT44(v69,v68),1);
    }
    *(char *)&a0[0x14] = 0xff;
    goto label_105e35238;
  }
  *(unsigned long *)&v3[8] = v43;
  *(unsigned long *)v3 = (unsigned long)v29;
  *(unsigned long *)&v4[8] = v45;
  *(unsigned long *)v4 = v44;
  v28 = v41;
  if ((char **)0x3 <= v25) {
    if ((v25 != (char **)0x3) && (CONCAT44(v69,v68) == -1)) {
      v38 = *(long *)CONCAT44(v70,v32) + -1;
      *(long *)CONCAT44(v70,v32) = v38;
      if (!v38)
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v32);
    }
    else if (CONCAT44(v69,v68))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v70,v32),CONCAT44(v69,v68),1);
  }
  *(unsigned __int128 *)v16 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v28,"sequencemessageslogin_idrevisionproducerworktreecommentsUntitledrecordedresolvedcapturedobservedThreadIdreadusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",8);
  v41 = SUB168(*(unsigned __int128 *)v16,8);
  v38 = v41; // branch-flip
  if (SUB168(*(unsigned __int128 *)v16,0) & 1) {
label_105e350b8:
    *a0 = 10;
    *(long *)&a0[2] = v38;
  }
  else {
    v29 = (char *)0x1091ecfd9;
    v43 = 0x28;
    if (v41 < 0) {
      v25 = &v29;
      v69 = 1;
      v68 = 0x62ff84c;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v30,0x109436771,&v25);
      *(unsigned long *)&a0[4] = CONCAT44(v53,v52);
      *(unsigned long *)&a0[6] = CONCAT44(v55,v54);
      *(unsigned long *)&a0[8] = CONCAT35(v57,v56);
      *(unsigned long *)&a0[10] = CONCAT35(v59,v58);
      memcpy(&v16[5],&v61,3);
      memcpy(&v16,&v60,5);
      memcpy(&v16[8],&v62,5);
      memcpy(&v16[0xd],&v63,3);
      *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v16;
      *(unsigned long *)&a0[0x10] = CONCAT44(v65,v64);
      *a0 = 2;
      a0[1] = v50;
      *(unsigned long *)&a0[2] = CONCAT44(v51,v30);
      goto label_105e351a8;
    }
    v33 = v41;
    *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v28,0x1091df145,0x11);
    v38 = SUB168(*(unsigned __int128 *)v12,8);
    if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e350b8;
    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v24,v38,(char *)0x1091ed001,0x2c);
    v21 = v51;
    if (v24 != 0xffffffff) { // branch-flip
label_105e35128:
      v35 = CONCAT44(v51,v30);
      *(unsigned long *)&a0[4] = CONCAT44(v53,v52);
      *(unsigned long *)&a0[6] = CONCAT44(v55,v54);
      *(unsigned long *)&a0[8] = CONCAT35(v57,v56);
      *(unsigned long *)&a0[10] = CONCAT35(v59,v58);
      memcpy(&v15[5],&v61,3);
      memcpy(&v15,&v60,5);
      memcpy(&v15[8],&v62,5);
      memcpy(&v15[0xd],&v63,3);
      *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v15;
      v76 = CONCAT44(v65,v64);
      v37 = v50;
      v36 = v24;
label_105e35144:
      *(unsigned long *)&a0[0x10] = v76;
      *a0 = v36;
      a0[1] = v37;
      *(unsigned long *)&a0[2] = v35;
    }
    else {
      v7 = CONCAT44(v51,v30);
      __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEEBa_(&v24,&v28,(char *)0x1091ed02d,0xe);
      if (CONCAT44(v50,v24) == 2) goto label_105e352e8;
      if (CONCAT44(v50,v24) != 1) {
        v50 = (unsigned long)&v33 >> 0x20;
        v24 = (unsigned int)&v33;
        v51 = 1;
        v30 = 0x6d3c274;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v34,0x10935a108,&v24);
        v30 = SUB84(*(unsigned long *)v34,4);
        v50 = SUB84(*(unsigned long *)v34,0);
        v52 = (unsigned int)((unsigned long)v47 >> 0x20);
        v51 = (unsigned int)v47;
        v54 = (unsigned int)((unsigned long)v48 >> 0x20);
        v53 = (unsigned int)v48;
        *a0 = 2;
        *(unsigned long *)&a0[1] = CONCAT44(v50,v24);
        *(unsigned long *)&a0[3] = CONCAT44(v51,v30);
        *(unsigned int *)&v12[8] = v53;
        *(unsigned long *)v12 = v47;
        *(unsigned int *)&v12[0xc] = v54;
        *(char (*)[16])&a0[4] = *(unsigned __int128 *)v12;
        goto label_105e351a8;
      }
      __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v24,CONCAT44(v51,v30),(char *)0x1091ed03b,0x2c);
      if (v24 != 0xffffffff) goto label_105e35128;
      v8 = CONCAT44(v51,v30);
      __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEEBa_(&v24,&v28,(char *)0x1091ed067,0x11);
      v36 = v24;
      v38 = CONCAT44(v50,v24);
      if (v38 != 2) {
        v9 = CONCAT44(v51,v30);
        __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEEBa_(&v24,&v28,0x10776b8d0,0x10);
        v37 = v24;
        v5 = CONCAT44(v50,v24);
        if (v5 != 2) {
          v10 = CONCAT44(v51,v30);
          __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&v24,a1,a2);
          if (v24 != 0xffffffff) {
            *(unsigned long *)((long)a0 + 0x15) = CONCAT17((char)v55,CONCAT43(v54,SUB43(v53,1)));
            *(unsigned long *)((long)a0 + 0x1d) = CONCAT53(v56,SUB43(v55,1));
            *(unsigned long *)((long)a0 + 0x25) = CONCAT53(v58,v57);
            *(unsigned long *)((long)a0 + 0x2d) = CONCAT53(v60,v59);
            *(unsigned long *)((long)a0 + 0x35) = CONCAT53(v62,v61);
            *(unsigned long *)((long)a0 + 0x3d) = CONCAT17((char)v65,CONCAT43(v64,v63));
            a0[0x11] = v65;
            *(unsigned int *)&v6[3] = v30;
            memcpy(&v6,(char *)&v50 + 1,3);
            *(unsigned int *)&v6[7] = v51;
            *(unsigned int *)&v6[0xb] = v52;
            v6[0xf] = (char)v53;
            *(char (*)[16])((long)a0 + 5) = *(unsigned __int128 *)v6;
            *a0 = v24;
            *(char *)&a0[1] = (char)v50;
            goto label_105e351a8;
          }
          v40 = v7;
          if (v50 & 1) {
            if (v36 & 1) { // branch-flip
              if (!(v37 & v9 <= v10)) {
label_105e35488:
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v39 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1);
                if (!v39)
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                v2[0xf] = s_1091eab8f[0x25b0];
                v2[0] = s_1091eab8f[0x25a1];
                v2[1] = s_1091eab8f[0x25a2];
                v2[2] = s_1091eab8f[0x25a3];
                v2[3] = s_1091eab8f[0x25a4];
                v2[4] = s_1091eab8f[0x25a5];
                v2[5] = s_1091eab8f[0x25a6];
                v2[6] = s_1091eab8f[0x25a7];
                v2[7] = s_1091eab8f[0x25a8];
                v2[8] = s_1091eab8f[0x25a9];
                v2[9] = s_1091eab8f[0x25aa];
                v2[10] = s_1091eab8f[0x25ab];
                v2[0xb] = s_1091eab8f[0x25ac];
                v2[0xc] = s_1091eab8f[0x25ad];
                v2[0xd] = s_1091eab8f[0x25ae];
                v2[0xe] = s_1091eab8f[0x25af];
                *v39 = *(unsigned __int128 *)v2;
                *(unsigned long *)&(*v39)[0xf] = CONCAT71(s_1091eab8f._9649_7_,s_1091eab8f[0x25b0]);
                *a0 = 2;
                a0[2] = 0x17;
                a0[3] = 0;
                *(char (**)[16])&a0[4] = v39;
                a0[6] = 0x17;
                a0[7] = 0;
                goto label_105e351a8;
              }
              v40 = (v10 - v9) + 1;
            }
            else {
              if (!((unsigned int)(v7 == 0) & (v37 ^ 1))) goto label_105e35488;
              v40 = 0;
            }
          }
          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend43sealed_history_replication_pack_entry_range(&v24,v41,v40,v38,v9,v5,v10);
          if (v24 != 0xffffffff) { // branch-flip
            v32 = v53;
            v71 = v55;
            v70 = v54;
            v25 = (char **)CONCAT44(v30,v50);
            v69 = v52;
            v68 = v51;
            *(unsigned long *)&a0[8] = CONCAT35(v57,v56);
            *(unsigned long *)&a0[10] = CONCAT35(v59,v58);
            *(unsigned long *)&a0[0xc] = CONCAT35(v61,v60);
            *(unsigned long *)&a0[0xe] = CONCAT35(v63,v62);
            *(unsigned long *)&a0[0x10] = CONCAT44(v65,v64);
            *(char ***)&a0[1] = v25;
            *(unsigned long *)&a0[3] = CONCAT44(v52,v51);
            *(unsigned int *)&v19[4] = v53;
            *(unsigned int *)v19 = v52;
            *(unsigned int *)&v19[8] = v54;
            *(unsigned int *)&v19[0xc] = v55;
            *(char (*)[16])&a0[4] = *(unsigned __int128 *)v19;
            *a0 = v24;
          }
          else {
            v49 = CONCAT44(v55,v54);
            *(unsigned int *)&v11[4] = v51;
            *(unsigned int *)v11 = v30;
            *(unsigned int *)&v11[8] = v52;
            *(unsigned int *)&v11[0xc] = v53;
            *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v28,0x1091e02f6,10);
            if (SUB168(*(unsigned __int128 *)v12,0) != 1) {
              __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v25,SUB168(*(unsigned __int128 *)v12,8),(char *)0x1091ed078,0x25);
              v23 = v69;
              v22 = v68;
              v36 = (unsigned int)v25;
              if ((unsigned int)v25 == 0xffffffff) {
                *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v28,(char *)0x1091ed09d,0x15);
                v38 = SUB168(*(unsigned __int128 *)v12,8);
                if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e350b8;
                __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v25,v38,(char *)0x1091ed0b2,0x30);
                v36 = (unsigned int)v25;
                if ((unsigned int)v25 == 0xffffffff) {
                  v50 = (unsigned long)*a2 >> 0x20;
                  v24 = (unsigned int)*a2;
                  v51 = (unsigned int)((unsigned long)a2[1] >> 0x20);
                  v30 = (unsigned int)a2[1];
                  v53 = v23;
                  v52 = v22;
                  v55 = SUB164(*(unsigned __int128 *)v16,0xc);
                  v54 = SUB164(*(unsigned __int128 *)v16,8);
                  v57 = (undefined3)((unsigned int)v21 >> 8);
                  v56 = (undefined5)v7;
                  v59 = (undefined3)(v40 >> 0x28);
                  v58 = (undefined5)v40;
                  v61 = (undefined3)((unsigned int)v69 >> 8);
                  v60 = (undefined5)CONCAT44(v69,v68);
                  v63 = 0;
                  v62 = 0;
                  v66 = SUB168(*(unsigned __int128 *)v11,8);
                  v65 = SUB164(*(unsigned __int128 *)v11,4);
                  v64 = SUB164(*(unsigned __int128 *)v11,0);
                  v67 = v49;
                  __RNvNtCs3D23YHuNlAj_7deltadb19history_replication38encode_history_replication_pack_prefix(&v25,&v24);
                  v35 = CONCAT44(v69,v68);
                  if (v25 != (char **)0xffffffffffffffff) {
                    v20 = CONCAT44(v70,v32);
                    if (v25)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v25,1);
                    *(unsigned __int128 *)v16 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v28,(char *)0x1091ed0e2,0x18);
                    v38 = SUB168(*(unsigned __int128 *)v16,8);
                    if (SUB168(*(unsigned __int128 *)v16,0) == 1) goto label_105e350b8;
                    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v25,v38,(char *)0x1091ed0fa,0x36);
                    v36 = (unsigned int)v25;
                    if ((unsigned int)v25 != 0xffffffff) goto label_105e355e0;
                    v1 = v20 + v8;
                    if ((!CARRY8(v20,v8)) && (v38 = CONCAT44(v69,v68) + v1, !CARRY8(CONCAT44(v69,v68),v1))) {
                      v63 = (undefined3)((unsigned long)v38 >> 0x28);
                      v62 = (undefined5)v38;
                      *(unsigned int *)&v18[4] = v65;
                      *(unsigned int *)v18 = v64;
                      *(unsigned long *)&v18[8] = v66;
                      *(unsigned long *)&a0[0x14] = v67;
                      *(unsigned long *)a0 = CONCAT44(v50,v24);
                      *(unsigned long *)&a0[2] = CONCAT44(v51,v30);
                      *(unsigned long *)&a0[4] = CONCAT44(v53,v52);
                      *(unsigned long *)&a0[6] = CONCAT44(v55,v54);
                      memcpy(&v14[5],&v57,3);
                      memcpy(&v14,&v56,5);
                      memcpy(&v14[8],&v58,5);
                      memcpy(&v14[0xd],&v59,3);
                      memcpy(&v17[5],&v61,3);
                      memcpy(&v17,&v60,5);
                      memcpy(&v17[8],&v62,5);
                      memcpy(&v17[0xd],&v63,3);
                      *(char (*)[16])&a0[8] = *(unsigned __int128 *)v14;
                      *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v17;
                      *(char (*)[16])&a0[0x10] = *(unsigned __int128 *)v18;
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v28);
                      goto label_105e35238;
                    }
                    v35 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091df1eb,0x37);
                  }
                  *a0 = 10;
                  *(unsigned long *)&a0[2] = v35;
                  goto label_105e351a8;
                }
              }
label_105e355e0:
              v35 = CONCAT44(v69,v68);
              *(unsigned long *)&a0[4] = CONCAT44(v70,v32);
              *(unsigned long *)&a0[6] = CONCAT44(v72,v71);
              *(unsigned long *)&a0[8] = v73;
              *(unsigned long *)&a0[10] = v74;
              *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v75;
              v37 = ((unsigned int *)&v25)[1];
              goto label_105e35144;
            }
            *a0 = 10;
            *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v12,8);
          }
          goto label_105e351a8;
        }
      }
label_105e352e8:
      *a0 = 10;
      *(unsigned long *)&a0[2] = CONCAT44(v51,v30);
    }
  }
label_105e351a8:
  *(char *)&a0[0x14] = 0xfe;
  v38 = *(long *)*(unsigned long *)v4;
  *(long *)*(unsigned long *)v4 = v38 + -1;
  if (!(v38 + -1))
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v4);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v28);
  if (v28)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v3,v28 << 5,8);
label_105e35238:
  v38 = *v31;
  *v31 = v38 + -1;
  LORelease();
  if (v38 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v31);
    return;
  }
  return;
}
