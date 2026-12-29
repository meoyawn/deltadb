// Generated c pseudocode; not original source.
// Address: 0x105ea6970; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend36prune_archived_history_delta_batchesB9_(unsigned int *a0,long a1,unsigned long a2,long a3,char (*a4)[16],long a5) // return-dupe x3
{
  unsigned long v1; // x10
  undefined16 v2 [2]; // q0 | stack - 0x28c | stack - 0x290 | stack - 0x2e0 | x9
  char v3 [16]; // q0 | stack - 0x280 | stack - 0x28c | stack - 0xf0
  char v4 [16]; // q0 | stack - 0x27c | stack - 0x280 | stack - 0x28b
  char v5 [16]; // q0 | stack - 0x27c | stack - 0x280
  char v6 [16]; // q0 | stack - 0x25c | stack - 0x260 | stack - 0x264 | stack - 0x268 | stack - 0x2b8 | stack - 0x2c0 | stack - 0xc0 | w9 | x0 | x1 | x25 | x26
  char v7 [16]; // q1 | stack - 0x148 | stack - 0x150 | stack - 0x170 | x8
  char v8 [8]; // q0 | stack - 0x12b | stack - 0x12f | stack - 0x130 | stack - 0x1a0 | x8
  char v9 [8]; // q0 | stack - 0x108 | stack - 0x12b | stack - 0x12f | stack - 0x130 | x9
  char v10 [16]; // q0 | stack - 0xdc | stack - 0xe0 | stack - 0xe4 | stack - 0xe8
  char v11 [16]; // q0 | q1 | stack - 0x140 | stack - 0x290 | stack - 0xdc | stack - 0xe0 | stack - 0xe4 | stack - 0xe8 | x1:x0
  char v12 [16]; // q0 | q1 | q2 | stack - 0x1c0 | stack - 0x280 | stack - 0xd8 | stack - 0xdc | stack - 0xe4 | stack - 0xf0
  char v13 [16]; // q0 | stack - 0xd4 | stack - 0xd8 | stack - 0xdc | stack - 0xe0
  char v14 [16]; // q0 | stack - 0xb8 | stack - 0xbc | stack - 0xc0
  void *v15; // stack - 0x280 | stack - 0x288 | stack - 0x2e8 | x22 | x24 | x8
  unsigned int v16; // stack - 0x290 | w8 | w9
  void *v17; // stack - 0x288 | stack - 0x2e8 | x10 | x24 | x8 | x9
  unsigned int v18; // stack - 0x28c | stack - 0xf0 | w8
  unsigned int v19; // stack - 0xe8
  unsigned long v20; // d0 | stack - 0x1f0
  unsigned char v21; // stack - 0x140 | w11
  long *v22; // stack - 0x100 | x8
  long v23; // stack - 0x118 | x8 | x9
  long v24; // stack - 0x188 | x27 | x8
  long v25; // stack - 0x2a8 | stack - 0x308 | x24 | x4 | x8 | x9
  long *v26; // stack - 0x198 | x8
  long v27; // stack - 0x1b0 | x8 | x9
  unsigned int v28; // stack - 0x27c | stack - 0xe0
  unsigned int v29; // stack - 0xc0
  long *v30 [2]; // stack - 0xa0 | x8
  long *v31 [4]; // stack - 0x80 | x8
  char (*v32)[16]; // stack - 0x1f8 | x21 | x3
  unsigned int v33; // stack - 0x278
  unsigned int v34; // stack - 0x260
  unsigned long v35 [2]; // stack - 0x248
  unsigned long v36 [2]; // stack - 0x230
  unsigned long v37 [2]; // stack - 0x218
  char v38 [8]; // d0 | stack - 0x1c8 | stack - 0xec
  long v39; // stack - 0x2f0 | stack - 0xc8 | x2 | x23
  unsigned long v40; // stack - 0x290 | stack - 0xc8 | tmp_ldxn | x1 | x10 | x25 | x26 | x8 | x9
  long *v41; // stack - 0x2a0 | stack - 0x2f8 | x0 | x21 | x26 | x8 | x9
  unsigned long v42; // x0 | x14
  unsigned long v43; // d1 | q0 | stack - 0x1a8 | stack - 0xe8 | x0 | x1 | x21 | x8
  unsigned long *v44; // x0
  unsigned int v45; // w9
  long v46; // x9
  char (*v47)[16]; // x10
  unsigned char v48; // b0 | d0 | h0 | s0 | w11
  unsigned long v49; // d2 | q1 | stack - 0xa8 | stack - 0xd0 | x15 | x24 | x25
  unsigned long v50; // x16
  long v51; // stack - 0x2a8 | stack - 0x2f8 | stack - 0x308 | stack - 0xc8 | x17 | x8 | x9
  long *v52; // stack - 0x2a0 | stack - 0x2f8 | x21 | x9
  char (*v53)[16]; // stack - 0x308 | x23 | x8
  char (*v54)[16]; // stack - 0x110 | x23 | x8
  long v55; // stack - 0x118 | stack - 0x1b0 | stack - 0x88 | x1 | x24 | x27 | x8 | x9
  long v56; // stack - 0x310 | x26 | x9
  long v57; // stack - 0x300 | x27 | x8 | x9
  long v58; // stack - 0x188 | stack - 0x298 | x26 | x27 | x9
  long *v59; // x28
  unsigned long v60; // q1
  long *v61; // stack - 0x2a0 | stack - 0x2f8 | x0 | x21 | x8 | x9
  long v62; // stack - 0x298 | x26 | x8
  unsigned int v63; // stack - 0x28c | w8 | w9
  void *v64; // stack - 0x288 | x10 | x22 | x8
  unsigned int v65; // stack - 0x280
  unsigned int v66; // stack - 0x27c
  unsigned int v67; // stack - 0x274
  unsigned int v68; // stack - 0x270
  unsigned int v69; // stack - 0x26c
  unsigned int v70; // stack - 0x268
  unsigned int v71; // stack - 0x264
  unsigned int v72; // stack - 0x25c | stack - 0xc0 | w9
  undefined5 v73; // stack - 0x258
  undefined3 v74; // stack - 0x253
  unsigned int v75; // stack - 0x250
  unsigned int v76; // stack - 0x24c | w10
  unsigned long v77; // stack - 0x238
  unsigned long v78; // stack - 0x220
  unsigned long v79; // stack - 0x208
  unsigned long v80; // q0 | stack - 0x1e8
  char v81 [16]; // q1 | stack - 0x1e0
  unsigned long v82; // q0 | stack - 0x1c0 | stack - 0xe4
  unsigned long v83; // stack - 0x1b8 | stack - 0xdc | x8
  unsigned long v84; // stack - 0x1a8 | x8
  unsigned long v85; // stack - 0x120 | stack - 0x190 | x10
  char v86 [16]; // q0 | stack - 0x158 | stack - 0x160 | stack - 0x180
  unsigned long v87; // d0 | stack - 0x160
  unsigned long v88; // q0 | stack - 0x158
  unsigned long v89; // d1 | stack - 0x150
  unsigned long v90; // q1 | stack - 0x148
  undefined7 v91; // stack - 0x13f
  char v92; // stack - 0x138
  unsigned int v93; // stack - 0x137
  unsigned int v94; // stack - 0x133
  int v95; // stack - 0x12f | w4
  char v96 [11]; // stack - 0x12b
  unsigned long v97; // stack - 0x120 | x10
  char (*v98)[16]; // stack - 0x110 | x8
  unsigned long v99; // stack - 0x120 | stack - 0xf8 | x10
  unsigned int v100; // stack - 0xec | w8 | w9
  unsigned int v101; // stack - 0x280 | stack - 0xe4
  unsigned int v102; // stack - 0x278 | stack - 0xdc
  unsigned int v103; // stack - 0x274 | stack - 0xd8
  unsigned int v104; // stack - 0x270 | stack - 0xd4
  unsigned long v105; // d0 | d1 | d2 | q0 | q1 | stack - 0xd0 | x0 | x24 | x8
  long v106; // d0 | q0 | q1 | q2 | stack - 0x2f0 | stack - 0x2f8 | stack - 0xc8 | x1 | x10 | x2 | x23 | x25 | x26 | x8 | x9
  unsigned int v107; // stack - 0xbc
  unsigned long v108; // d0 | q0 | q1 | stack - 0xb8
  unsigned long v109; // q0 | stack - 0xb0 | x10 | x11 | x8
  unsigned long v110; // q1 | stack - 0xa8 | stack - 0xd0 | x1 | x24 | x25 | x8
  unsigned long v111; // stack - 0x90 | x8
  long v112; // stack - 0x88 | stack - 0xc8 | x1 | x10 | x24 | x25
  
  if (!a5) {
    a0[2] = 0;
    a0[3] = 0;
    a0[4] = 0;
    a0[5] = 0;
    *a0 = 0xffffffff;
    return;
  }
  v39 = a3;
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v16,a1,a2);
  if (v16 != 0xffffffff) {
    *(unsigned long *)&a0[4] = CONCAT44(v66,v65);
    *(unsigned long *)&a0[6] = CONCAT44(v67,v33);
    *(unsigned long *)&a0[8] = CONCAT44(v69,v68);
    *(unsigned long *)&a0[10] = CONCAT44(v71,v70);
    *(unsigned long *)&a0[0xc] = CONCAT44(v72,v34);
    *(unsigned long *)&a0[0xe] = CONCAT35(v74,v73);
    *(unsigned long *)&a0[0x10] = CONCAT44(v76,v75);
    *a0 = v16;
    a0[1] = v63;
    *(void **)&a0[2] = v64;
    return;
  }
  v17 = v64;
  __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&v16,a1,a2);
  if (v16 != 0xffffffff) { // branch-flip
    *(unsigned long *)((long)a0 + 0x15) = CONCAT17((char)v67,CONCAT43(v33,SUB43(v66,1)));
    *(unsigned long *)((long)a0 + 0x1d) = CONCAT17((char)v69,CONCAT43(v68,SUB43(v67,1)));
    *(unsigned long *)((long)a0 + 0x25) = CONCAT17((char)v71,CONCAT43(v70,SUB43(v69,1)));
    *(unsigned long *)((long)a0 + 0x2d) = CONCAT17((char)v72,CONCAT43(v34,SUB43(v71,1)));
    *(unsigned long *)((long)a0 + 0x35) = CONCAT53(v73,SUB43(v72,1));
    *(unsigned long *)((long)a0 + 0x3d) = CONCAT17((char)v76,CONCAT43(v75,v74));
    a0[0x11] = v76;
    *(unsigned long *)&v4[3] = (unsigned long)v64;
    memcpy(&v4,(char *)&v63 + 1,3);
    *(unsigned int *)&v4[0xb] = v65;
    v4[0xf] = (char)v66;
    *(char (*)[16])((long)a0 + 5) = *(unsigned __int128 *)v4;
    *a0 = v16;
    *(char *)&a0[1] = (char)v63;
  }
  else if (v63 & 1) { // branch-flip
    __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend59history_replication_archive_pack_metadata_for_delta_batchesB9_(&v16,a1,a2,a3,a4,a5);
    if (v16 != 0xffffffff) { // branch-flip
      *(unsigned long *)&v3[4] = (unsigned long)v64;
      *(unsigned int *)v3 = v63;
      *(unsigned int *)&v3[0xc] = v65;
      v101 = v65;
      v19 = (unsigned long)v64 >> 0x20;
      v100 = (unsigned int)v64;
      v18 = v63;
      v102 = v33;
      v28 = v66;
      v104 = v68;
      v103 = v67;
      v105 = CONCAT44(v70,v69);
      v106 = CONCAT44(v34,v71);
      *(unsigned long *)&a0[0xe] = CONCAT35(v74,v73);
      *(unsigned long *)&a0[0x10] = CONCAT44(v76,v75);
      *(char (*)[16])&a0[1] = *(unsigned __int128 *)v3;
      *(unsigned long *)&a0[5] = CONCAT44(v33,v66);
      *(unsigned long *)&a0[7] = CONCAT44(v68,v67);
      *(unsigned long *)&a0[9] = v105;
      *(long *)&a0[0xb] = v106;
      a0[0xd] = v72;
      *a0 = v16;
    }
    else {
      *(unsigned int *)&v6[4] = v71;
      *(unsigned int *)v6 = v70;
      *(unsigned int *)&v6[8] = v34;
      *(unsigned int *)&v6[0xc] = v72;
      *(unsigned __int128 *)v11 = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtCs8Mbv00yxnRz_4core4cell4CellTyyEEE4withNCNvMNtNtBa_4hash6randomNtB1I_11RandomState3new0B21_ECs3D23YHuNlAj_7deltadb(0x10993c130);
      v106 = SUB168(*(unsigned __int128 *)v11,8);
      v105 = SUB168(*(unsigned __int128 *)v11,0);
      v101 = SUB164(dat_10993c138,0xc);
      v19 = SUB164(dat_10993c138,8);
      v100 = SUB164(dat_10993c138,4);
      v18 = SUB164(dat_10993c138,0);
      v102 = (unsigned int)((unsigned long)dat_10993c148 >> 0x20);
      v28 = (unsigned int)dat_10993c148;
      v104 = (unsigned int)((unsigned long)dat_10993c150 >> 0x20);
      v103 = (unsigned int)dat_10993c150;
      v40 = a5 << 5;
      v53 = &a4[-2];
      do {
        if (!v40) {
          __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend31history_delta_batch_payload_idsB9_(&v16,a1,a2,a4,a5);
          if (v16 != 0xffffffff) { // branch-flip
            *(unsigned int *)&v5[8] = v65;
            *(unsigned long *)v5 = (unsigned long)v64;
            *(unsigned int *)&v5[0xc] = v66;
            *(unsigned long *)&a0[8] = CONCAT44(v69,v68);
            *(unsigned long *)&a0[10] = CONCAT44(v71,v70);
            *(unsigned long *)&a0[0xc] = CONCAT44(v72,v34);
            *(unsigned long *)&a0[0xe] = CONCAT35(v74,v73);
            *(unsigned long *)&a0[0x10] = CONCAT44(v76,v75);
            *(char (*)[16])&a0[2] = *(unsigned __int128 *)v5;
            *(unsigned long *)&a0[6] = CONCAT44(v67,v33);
            *a0 = v16;
            a0[1] = v63;
          }
          else {
            v15 = v64;
            v43 = CONCAT44(v66,v65);
            v91 = (undefined7)((unsigned long)(a1 + 0x88) >> 8);
            v21 = a1 + 0x88;
            __RNvNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs14prune_payloads(&v16,&v21,0x10993d3a8,&v17[0x10],v43,CONCAT44(v67,v33));
            if (CONCAT44(v63,v16) != 1) { // branch-flip
              *(unsigned long *)&a0[4] = CONCAT44(v66,v65);
              v45 = 0xffffffff;
            }
            else {
              v45 = 10;
            }
            *a0 = v45;
            *(void **)&a0[2] = v64;
            if (v15)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,(long)v15 << 5,8);
          }
          goto label_105ea7520;
        }
        v54 = &v53[2];
        *(unsigned __int128 *)v11 = *v54;
        *(unsigned __int128 *)v12 = v53[3];
        v64 = SUB168(*(unsigned __int128 *)v11,8);
        v63 = SUB164(*(unsigned __int128 *)v11,4);
        v16 = SUB164(*(unsigned __int128 *)v11,0);
        v67 = SUB164(*(unsigned __int128 *)v12,0xc);
        v33 = SUB164(*(unsigned __int128 *)v12,8);
        v66 = SUB164(*(unsigned __int128 *)v12,4);
        v65 = SUB164(*(unsigned __int128 *)v12,0);
        if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBR_(&v18,&v16) & 1) break;
        v40 -= 0x20;
        v53 = v54;
      } while (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtBQ_37HistoryReplicationArchivePackMetadataNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE12contains_keyBO_EBS_(v2,v54) & 1);
      v43 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091f9970,0x37);
      *a0 = 10;
      *(unsigned long *)&a0[2] = v43;
label_105ea7520:
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v18);
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history6FileIduEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v2);
    }
  }
  else if (0 <= *(long *)&v17[0x70]) { // branch-flip
    v100 = 1;
    v18 = 0x91ebf89;
    v101 = 0;
    v19 = 0x1e;
    if (0 <= a3) {
      v41 = (long *)(*dat_1099fcff8)();
      if (*(char *)&v41[2] != '\x01') { // branch-flip
        *(unsigned __int128 *)v11 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        *(long *)&v6[8] = SUB168(*(unsigned __int128 *)v11,8);
        *(long *)v6 = SUB168(*(unsigned __int128 *)v11,0);
        v41[1] = *(long *)&v6[8];
        *(char *)&v41[2] = 1;
      }
      else {
        *(long *)v6 = *v41;
        *(long *)&v6[8] = v41[1];
      }
      *v41 = *(long *)v6 + 1;
      __RINvMsa_NtCs3fRkGY2FHAU_9hashbrown3rawNtB6_13RawTableInner22fallible_with_capacityNtNtCshxvaOLs88l5_5alloc5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v16,0x20,8,a5,1);
      *(unsigned int *)&v2[0][4] = v63;
      *(unsigned int *)v2[0] = v16;
      *(unsigned long *)&v2[0][8] = (long)v64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v61 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a5 * 0x18,8);
      if (v61) {
        v56 = 0;
        v57 = 0;
        v15 = &v17[0x10];
        v40 = a1 + 0x88;
        v62 = 0;
        v64 = (void *)0x10993e048;
        v67 = 0;
        v33 = 0;
        v79 = 0;
        v53 = &a4[a5 * 2];
        v71 = 0;
        v70 = 0;
        v72 = 0;
        v34 = 0;
        v76 = 0;
        v75 = 0;
        v35[0] = 0;
        v77 = 0;
        v36[0] = 0;
        v78 = 0;
        v37[0] = 0;
        v25 = a5;
label_105ea6be8:
        v66 = (unsigned int)((unsigned long)v15 >> 0x20);
        v65 = SUB84(v15,0);
        v63 = v40 >> 0x20;
        v16 = v40;
        v20 = *(unsigned long *)*a4;
        v80 = ((unsigned long *)*a4)[1];
        *(unsigned __int128 *)v81 = a4[1];
        *(unsigned __int128 *)v12 = *a4;
        *(unsigned __int128 *)v11 = a4[1];
        v101 = SUB164(*(unsigned __int128 *)v12,0xc);
        v19 = SUB164(*(unsigned __int128 *)v12,8);
        v100 = SUB164(*(unsigned __int128 *)v12,4);
        v18 = SUB164(*(unsigned __int128 *)v12,0);
        v104 = SUB164(*(unsigned __int128 *)v11,0xc);
        v103 = SUB164(*(unsigned __int128 *)v11,8);
        v102 = SUB164(*(unsigned __int128 *)v11,4);
        v28 = SUB164(*(unsigned __int128 *)v11,0);
        v32 = a4;
        if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBR_(v2,&v18) & 1) {
          v43 = 0x10935cebf;
          goto label_105ea7820;
        }
        v15 = v17;
        v43 = ((unsigned long *)*a4)[1];
        *(unsigned __int128 *)v11 = a4[1];
        v100 = (unsigned long)*(unsigned long *)*a4 >> 0x20;
        v18 = (unsigned int)*(unsigned long *)*a4;
        v101 = (unsigned int)((unsigned long)v43 >> 0x20);
        v19 = v43;
        v104 = SUB164(*(unsigned __int128 *)v11,0xc);
        v103 = SUB164(*(unsigned __int128 *)v11,8);
        v102 = SUB164(*(unsigned __int128 *)v11,4);
        v28 = SUB164(*(unsigned __int128 *)v11,0);
        *(unsigned __int128 *)v11 = *(char (*)[16])((long)*a4 + 8);
        v93 = SUB164(*(unsigned __int128 *)v11,9);
        v92 = SUB161(*(unsigned __int128 *)v11,8);
        v91 = SUB167(*(unsigned __int128 *)v11,1);
        v21 = SUB161(*(unsigned __int128 *)v11,0);
        v95 = (unsigned long)*(unsigned long *)&a4[1][5] >> 0x20;
        v94 = (unsigned int)*(unsigned long *)&a4[1][5];
        if (*(long *)&v17[0x28]) {
          a4 = &a4[2];
          v42 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&v17[0x30],&v19);
          v40 = 0;
          v55 = *(long *)&v15[0x10];
          v1 = *(unsigned long *)&v15[0x18];
          v48 = v42 >> 0x39;
          v42 &= v1;
          v43 = *(unsigned long *)(v55 + v42);
          v49 = CONCAT17(-((unsigned char)((unsigned long)v43 >> 0x38) == v48),CONCAT16(-((unsigned char)((unsigned long)v43 >> 0x30) == v48),CONCAT15(-((unsigned char)((unsigned long)v43 >> 0x28) == v48),CONCAT14(-((unsigned char)((unsigned long)v43 >> 0x20) == v48),CONCAT13(-((unsigned char)((unsigned long)v43 >> 0x18) == v48),CONCAT12(-((unsigned char)((unsigned long)v43 >> 0x10) == v48),CONCAT11(-((unsigned char)((unsigned long)v43 >> 8) == v48),-((unsigned char)v43 == v48))))))));
          while( true ) {
            v49 &= 0x8080808080808080;
            if (v49) {
              if (v21 & 1) { // branch-flip
                do {
                  v50 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
                  v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                  v50 = v42 + ((unsigned long)LZCOUNT(v50 >> 0x20 | v50 << 0x20) >> 3) & v1;
                  v51 = v55 + v50 * -0x20;
                  if ((*(unsigned char *)(v51 + -0x20) == v21) && (CONCAT44(v94,v93) == *(long *)(v51 + -0x17) && CONCAT17(v92,v91) == *(long *)(v51 + -0x1f))) goto label_105ea6d4c;
                  v49 = v49 - 1 & v49;
                } while (v49);
              }
              else {
                do {
                  v50 = (v49 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v49 >> 7 & 0xff00ff00ff00ff) << 8;
                  v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                  v50 = v42 + ((unsigned long)LZCOUNT(v50 >> 0x20 | v50 << 0x20) >> 3) & v1;
                  v51 = v55 + v50 * -0x20;
                  if ((*(unsigned char *)(v51 + -0x20) == v21) && ((CONCAT17(v92,v91) == *(long *)(v51 + -0x1f) && CONCAT44(v94,v93) == *(long *)(v51 + -0x17)) && v95 == *(int *)(v51 + -0xf))) goto label_105ea6d4c;
                  v49 = v49 - 1 & v49;
                } while (v49);
              }
            }
            if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v43 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v43 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v43 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v43 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v43 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v43 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v43 >> 8) == '\xff'),-((char)v43 == '\xff')))))))),1) & 1) break;
            v40 += 8;
            v42 = v42 + v40 & v1;
            v43 = *(unsigned long *)(v55 + v42);
            v49 = CONCAT17(-((unsigned char)((unsigned long)v43 >> 0x38) == v48),CONCAT16(-((unsigned char)((unsigned long)v43 >> 0x30) == v48),CONCAT15(-((unsigned char)((unsigned long)v43 >> 0x28) == v48),CONCAT14(-((unsigned char)((unsigned long)v43 >> 0x20) == v48),CONCAT13(-((unsigned char)((unsigned long)v43 >> 0x18) == v48),CONCAT12(-((unsigned char)((unsigned long)v43 >> 0x10) == v48),CONCAT11(-((unsigned char)((unsigned long)v43 >> 8) == v48),-((unsigned char)v43 == v48))))))));
          }
        }
        v91 = (undefined7)((unsigned long)&v32 >> 8);
        v21 = (unsigned char)&v32;
        v94 &= 0xff000000;
        v93 = 0x105d7fe;
        v92 = 0x80;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v19,0x10935959a,&v21);
        *(unsigned long *)&a0[6] = CONCAT44(v104,v103);
        *(unsigned long *)&a0[8] = v105;
        *(long *)&a0[10] = v106;
        *(unsigned long *)&a0[0xc] = CONCAT44(v107,v29);
        *(unsigned long *)&a0[0xe] = v108;
        *(unsigned long *)&a0[0x10] = v109;
        *(unsigned int *)&v10[4] = v101;
        *(unsigned int *)v10 = v19;
        *(unsigned int *)&v10[8] = v28;
        *(unsigned int *)&v10[0xc] = v102;
        *a0 = 8;
        a0[1] = v100;
        *(char (*)[16])&a0[2] = *(unsigned __int128 *)v10;
        goto label_105ea730c;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a5 * 0x18);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x34); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
label_105ea7890:
    v63 = (unsigned long)&v18 >> 0x20;
    v16 = (unsigned int)&v18;
    v64 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v43 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v16);
    *a0 = 10;
    *(unsigned long *)&a0[2] = v43;
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v44 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x34,1);
    if (!v44) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x34);
    }
    *(unsigned int *)&v44[6] = 0x79726f74;
    *v44 = dat_1091f993c;
    v44[1] = dat_1091f9944;
    v44[2] = dat_1091f994c;
    v44[3] = dat_1091f9954;
    *(char (*)[16])&v44[4] = dat_1091f995c;
    *a0 = 8;
    a0[2] = 0x34;
    a0[3] = 0;
    *(unsigned long **)&a0[4] = v44;
    a0[6] = 0x34;
    a0[7] = 0;
  }
  goto label_105ea6a64;
label_105ea6d4c:
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE33history_delta_batch_node_locationB9_(&v18,a1,a2,*(long *)&v15[0x70],*(unsigned long *)(v55 + v50 * -0x20 + -8),CONCAT44(v100,v18),&v20,&v16);
  v40 = v106;
  if (v18 != 0xffffffff) {
    *(unsigned long *)&a0[0xc] = CONCAT44(v107,v29);
    *(unsigned long *)&a0[0xe] = v108;
    *(unsigned long *)&a0[0x10] = v109;
    *(unsigned int *)&v11[4] = v101;
    *(unsigned int *)v11 = v19;
    *(unsigned int *)&v11[8] = v28;
    *(unsigned int *)&v11[0xc] = v102;
    *a0 = v18;
    a0[1] = v100;
    *(char (*)[16])&a0[2] = *(unsigned __int128 *)v11;
    *(unsigned long *)&a0[6] = CONCAT44(v104,v103);
    *(unsigned long *)&a0[8] = v105;
    *(long *)&a0[10] = v106;
    goto label_105ea730c;
  }
  v49 = v105;
  if (v106 < (long)v105) {
    v100 = (unsigned long)&v32 >> 0x20;
    v18 = (unsigned int)&v32;
    v101 = 1;
    v19 = 0x5d7fe80;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v38,0x10935cf3b,&v18);
    v19 = SUB84(*(unsigned long *)v38,4);
    v100 = SUB84(*(unsigned long *)v38,0);
    v28 = (unsigned int)((unsigned long)v82 >> 0x20);
    v101 = (unsigned int)v82;
    v103 = (unsigned int)((unsigned long)v83 >> 0x20);
    v102 = (unsigned int)v83;
    *a0 = 2;
    *(unsigned long *)&a0[1] = CONCAT44(v100,v18);
    *(unsigned long *)&a0[3] = CONCAT44(v101,v19);
    *(unsigned int *)&v12[8] = v102;
    *(unsigned long *)v12 = v82;
    *(unsigned int *)&v12[0xc] = v103;
    *(char (*)[16])&a0[4] = *(unsigned __int128 *)v12;
    goto label_105ea730c;
  }
  if (!(v19 & 1)) {
    v43 = 0x1093595cf;
label_105ea7820:
    v100 = (unsigned long)&v32 >> 0x20;
    v18 = (unsigned int)&v32;
    v101 = 1;
    v19 = 0x5d7fe80;
    v43 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v43,&v18);
    *a0 = 10;
    *(unsigned long *)&a0[2] = v43;
    goto label_105ea730c;
  }
  v110 = CONCAT44(v102,v28);
  v51 = CONCAT44(v104,v103);
  v100 = 0;
  v18 = 1;
  v101 = (unsigned int)((unsigned long)*(long *)&v17[0x70] >> 0x20);
  v19 = *(long *)&v17[0x70];
  v105 = 1;
  v109 = 1;
  v106 = a3;
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v21,a1 + 0x88,0x1091f963f,0x96,&v18,3,1);
  v55 = CONCAT71(v91,v21);
  v43 = CONCAT35((undefined3)v94,CONCAT41(v93,v92));
  if (v55 == -1) {
    *a0 = 10;
    *(unsigned long *)&a0[2] = v43;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v18,3);
    goto label_105ea730c;
  }
  *(unsigned int *)&v8[1] = v95;
  v8[0] = ((char *)&v94)[3];
  memcpy(&v8[5],&v96,0xb);
  v85 = v97;
  v27 = v55;
  v84 = v43;
  if (3 <= CONCAT44(v100,v18)) {
    if ((CONCAT44(v100,v18) != 3) && (CONCAT44(v101,v19) == -1)) {
      v55 = *(long *)CONCAT44(v102,v28) + -1;
      *(long *)CONCAT44(v102,v28) = v55;
      if (!v55)
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v28);
    }
    else if (CONCAT44(v101,v19))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v102,v28),CONCAT44(v101,v19),1);
  }
  if (3 <= v105) {
    if ((v105 != 3) && (v106 == -1)) {
      v55 = *(long *)CONCAT44(v107,v29) + -1;
      *(long *)CONCAT44(v107,v29) = v55;
      if (!v55)
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v29);
    }
    else if (v106)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v107,v29),v106,1);
  }
  if (3 <= v109) {
    if ((v109 != 3) && (v110 == 0xffffffffffffffff)) {
      v55 = *v30[0];
      *v30[0] = v55 + -1;
      if (!(v55 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v30);
    }
    else if (v110)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30[0],v110,1);
  }
  if (*(unsigned long *)v8 != 1) { // branch-flip
    v100 = (unsigned long)&v32 >> 0x20;
    v18 = (unsigned int)&v32;
    v101 = 1;
    v19 = 0x5d7fe80;
    v102 = (unsigned int)((unsigned long)&v39 >> 0x20);
    v28 = SUB84(&v39,0);
    v104 = 1;
    v103 = 0x6d3c274;
    v43 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ceef,&v18);
    *a0 = 10;
    *(unsigned long *)&a0[2] = v43;
  }
  else {
    v100 = 0;
    v18 = 1;
    v101 = (unsigned int)((unsigned long)*(long *)&v17[0x70] >> 0x20);
    v19 = *(long *)&v17[0x70];
    v105 = 1;
    v109 = 1;
    v110 = v49;
    v111 = 1;
    v112 = v40;
    v106 = v51;
    __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v21,a1 + 0x88,0x1091f96d5,0xcc,&v18,4,1);
    v55 = CONCAT71(v91,v21);
    v54 = (char (*)[16])CONCAT35((undefined3)v94,CONCAT41(v93,v92));
    if (v55 != -1) { // branch-flip
      *(unsigned int *)&v9[1] = v95;
      v9[0] = ((char *)&v94)[3];
      memcpy(&v9[5],&v96,0xb);
      v99 = v97;
      if (*(unsigned long *)v9) { // branch-flip
        v58 = *(long *)*v54;
        v87 = *(unsigned long *)&(*v54)[8];
        v88 = *(unsigned long *)v54[1];
        v89 = *(unsigned long *)&v54[1][8];
        v90 = *(unsigned long *)v54[2];
        v47 = (char (*)[16])((long)v54 + ((long)*(unsigned long *)v9 + -1) * 0x28);
        *(unsigned __int128 *)v11 = *v47;
        v43 = *(unsigned long *)v47[1];
        v60 = *(unsigned long *)&v47[1][8];
        *(unsigned long *)v54[2] = *(unsigned long *)v47[2];
        *v54 = *(unsigned __int128 *)v11;
        *(unsigned long *)v54[1] = v43;
        *(unsigned long *)&v54[1][8] = v60;
        v22 = SUB118(v96._0_11_,3);
        *(unsigned long *)v9 = (char[8])((long)*(unsigned long *)v9 + -1);
      }
      else {
        v58 = -1;
      }
      v46 = *v22;
      *v22 = v46 + -1;
      v23 = v55;
      v98 = v54;
      if (!(v46 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v22);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v23);
      if (v23)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v98,v23 * 0x28,8);
      if (v58 == -1) {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x1091f97a1,0x3b,0x10993f828);
        goto label_105ea7890;
      }
      *(unsigned long *)&v86[8] = v88;
      *(unsigned long *)v86 = v87;
      *(unsigned long *)&v7[8] = v90;
      *(unsigned long *)v7 = v89;
      v24 = v58;
      *(unsigned __int128 *)v11 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v24,(char *)0x1091eebe2,5);
      v55 = SUB168(*(unsigned __int128 *)v11,8);
      if (!(SUB168(*(unsigned __int128 *)v11,0) & 1)) {
        v58 = *(long *)*(unsigned long *)v7;
        *(long *)*(unsigned long *)v7 = v58 + -1;
        if (!(v58 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v7);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v24);
        if (v24)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v86,v24 << 5,8);
        if (3 <= CONCAT44(v100,v18)) {
          if ((CONCAT44(v100,v18) != 3) && (CONCAT44(v101,v19) == -1)) {
            v58 = *(long *)CONCAT44(v102,v28) + -1;
            *(long *)CONCAT44(v102,v28) = v58;
            if (!v58)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v28);
          }
          else if (CONCAT44(v101,v19))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v102,v28),CONCAT44(v101,v19),1);
        }
        if (3 <= v105) {
          if ((v105 != 3) && (v106 == -1)) {
            v58 = *(long *)CONCAT44(v107,v29) + -1;
            *(long *)CONCAT44(v107,v29) = v58;
            if (!v58)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v29);
          }
          else if (v106)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v107,v29),v106,1);
        }
        if (3 <= v109) {
          if ((v109 != 3) && (v110 == 0xffffffffffffffff)) {
            v58 = *v30[0];
            *v30[0] = v58 + -1;
            if (!(v58 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v30);
          }
          else if (v110)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30[0],v110,1);
        }
        if (3 <= v111) {
          if ((v111 != 3) && (v112 == -1)) {
            v58 = *v31[0];
            *v31[0] = v58 + -1;
            if (!(v58 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v31);
          }
          else if (v112)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31[0],v112,1);
        }
        v58 = v62;
        v24 = 0x1091f97dc;
        *(unsigned long *)v86 = 0x1f;
        if (0 <= v55) {
          if (v55)
            v56 += 1;
          if (v62 == v25)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&v25);
          v41 = &v61[v58 * 3];
          *v41 = v51;
          v41[1] = v49;
          v41[2] = v40;
          v62 = v58 + 1;
          v40 = *v26;
          *v26 = v40 + -1;
          if (!(v40 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v26);
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v27);
          if (v27)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v27 * 0x28,8);
          v41 = v61;
          v51 = v25;
          v15 = (void *)CONCAT44(v66,v65);
          v40 = CONCAT44(v63,v16);
          v57 += v55;
          if (a4 == v53) goto label_105ea71b4;
          goto label_105ea6be8;
        }
        v91 = (undefined7)((unsigned long)&v24 >> 8);
        v21 = (unsigned char)&v24;
        v94 &= 0xff000000;
        v93 = 0x1062ff8;
        v92 = 0x4c;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v19,0x109436771,&v21);
        *(unsigned long *)&a0[4] = CONCAT44(v102,v28);
        *(unsigned long *)&a0[6] = CONCAT44(v104,v103);
        *(unsigned long *)&a0[8] = v105;
        *(long *)&a0[10] = v106;
        *(unsigned int *)&v14[4] = v107;
        *(unsigned int *)v14 = v29;
        *(unsigned long *)&v14[8] = v108;
        *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v14;
        *(unsigned long *)&a0[0x10] = v109;
        *a0 = 2;
        a0[1] = v100;
        *(unsigned long *)&a0[2] = CONCAT44(v101,v19);
        goto label_105ea7664;
      }
      *a0 = 10;
      *(long *)&a0[2] = v55;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v24);
    }
    else {
      *a0 = 10;
      *(char (**)[16])&a0[2] = v54;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v18,4);
  }
label_105ea7664:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection11QueryResultEBH_(&v27);
label_105ea730c:
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs9StoredRunENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&v33);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs10RunSummaryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&v34);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecNtNtNtB19_7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(v35);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(v36);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeyEEENtNtB26_4drop4Drop4dropB19_(v37);
  if (v25)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v25 * 0x18,8);
  goto label_105ea77e4;
label_105ea71b4:
  if (v62) {
    v59 = &v61[v62 * 3];
    v52 = v61;
    do {
      v40 = *v52;
      v49 = v52[1];
      v55 = v52[2];
      __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE44release_packed_history_delta_values_in_rangeB9_(&v18,a1,*(long *)&v17[0x70],v40,v49,v55);
      if (v18 != 0xffffffff) {
        *(unsigned long *)&a0[8] = v105;
        *(long *)&a0[10] = v106;
        *(unsigned long *)&a0[0xc] = CONCAT44(v107,v29);
        *(unsigned long *)&a0[0xe] = v108;
        *(unsigned long *)&a0[0x10] = v109;
        *(unsigned int *)&v13[4] = v102;
        *(unsigned int *)v13 = v28;
        *(unsigned int *)&v13[8] = v103;
        *(unsigned int *)&v13[0xc] = v104;
        *(unsigned long *)a0 = CONCAT44(v100,v18);
        *(unsigned long *)&a0[2] = CONCAT44(v101,v19);
        *(char (*)[16])&a0[4] = *(unsigned __int128 *)v13;
label_105ea77bc:
        if (v51)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v51 * 0x18,8);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v16);
label_105ea77e4:
        if (*(long *)&v2[0][8]) {
          v40 = *(long *)&v2[0][8] * 0x21 + 0x29;
          if (v40)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(long *)v2[0] + *(long *)&v2[0][8] * -0x20 + -0x20,v40,8);
        }
        goto label_105ea6a64;
      }
      v100 = 0;
      v18 = 1;
      v101 = (unsigned int)((unsigned long)*(long *)&v17[0x70] >> 0x20);
      v19 = *(long *)&v17[0x70];
      v105 = 1;
      v109 = 1;
      v111 = 1;
      v106 = v40;
      v110 = v49;
      v112 = v55;
      *(unsigned __int128 *)v11 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f97fb,0xa8,&v18,4);
      v43 = SUB168(*(unsigned __int128 *)v11,8);
      if (SUB168(*(unsigned __int128 *)v11,0) & 1) {
label_105ea7788:
        *a0 = 10;
        *(unsigned long *)&a0[2] = v43;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v18,4);
        goto label_105ea77bc;
      }
      *(unsigned __int128 *)v11 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f98a3,0x99,&v18,4);
      v43 = SUB168(*(unsigned __int128 *)v11,8);
      if (SUB168(*(unsigned __int128 *)v11,0) & 1) goto label_105ea7788;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v18,4);
      v52 = &v52[3];
    } while (v52 != v59);
  }
  if (v51)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v51 * 0x18,8);
  *(long *)&a0[2] = v56;
  *(long *)&a0[4] = v57;
  *a0 = 0xffffffff;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v16);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(v2);
label_105ea6a64:
  v40 = *(long *)v17;
  *(long *)v17 = v40 + -1;
  LORelease();
  if (v40 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v17);
  return;
}
