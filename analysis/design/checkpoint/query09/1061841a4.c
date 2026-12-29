// Generated c pseudocode; not original source.
// Address: 0x1061841a4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsc_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_22CheckpointWorktreeFile25install_checkpoint_object(unsigned short *a0,char *a1,char (*a2)[16],void *a3) // return-dupe x7
{
  long *v1; // x10 | x26
  char (*v2)[16]; // x10 | x23 | x9
  bool v3; // tmp
  char *v4; // x10 | x9
  char v5 [15]; // stack - 0x449 | stack - 0x44c | stack - 0x450 | stack - 0x5df
  char v6 [16]; // q0 | stack - 0x440 | stack - 0x441 | stack - 0x460 | stack - 0x570 | stack - 0x5d0
  char (*v7)[16]; // d0 | stack - 0x6e8 | x24
  unsigned char v8; // stack - 0x6e0 | w21
  char (*v9)[16]; // stack - 0x78 | stack - 0xac8 | stack - 0xad0 | w19 | w20 | w8 | x1 | x20 | x22 | x26 | x8
  void *v10; // stack - 0xf38
  void *v11; // stack - 0x1010 | stack - 0xac0 | x21
  unsigned long v12 [4]; // stack - 0xf20
  unsigned long v13 [17]; // stack - 0xff8
  unsigned long v14; // stack - 0xf30
  unsigned long v15; // stack - 0x1008
  unsigned long v16; // stack - 0xf28
  unsigned long v17; // stack - 0x1000
  int v18 [236]; // stack - 0xab8 | w12
  char (*v19)[16]; // stack - 0x1018 | stack - 0xac8 | x26 | x8
  char (*v20)[16]; // d0 | stack - 0x459 | stack - 0x6e8 | stack - 0x708 | stack - 0xac8 | x22 | x24 | x25
  unsigned long v21; // d0 | stack - 0x570 | stack - 0x6ff
  char v22 [944]; // stack - 0xe80
  char v23; // stack - 0x6f8
  char v24 [944]; // stack - 0x428
  undefined7 v25; // stack - 0x6ff
  unsigned long v26; // q0 | stack - 0x6e0 | w21
  char v27 [7]; // stack - 0x460
  int v28; // w0 | w9
  void *v29; // stack - 0x700 | stack - 0xac0 | x0 | x20 | x22
  unsigned long *v30; // stack - 0x1030 | stack - 0x1060 | x10 | x26 | x28 | x8 | x9
  char v31; // stack - 0xac8 | w19 | w23 | w9
  unsigned long *v32; // stack - 0x1038 | stack - 0x1048 | x0 | x10 | x11 | x9
  unsigned long v33; // stack - 0x561 | x0 | x9
  unsigned long v34; // x10 | x2
  unsigned long *v35; // stack - 0x1040 | stack - 0x1050 | x10 | x12 | x8 | x9
  unsigned char v36; // stack - 0x6e0 | w19 | w21
  bool v37; // w22
  void **v38; // stack - 0x1028 | stack - 0x1058 | x10 | x25 | x27
  char (*v39)[16]; // d0 | stack - 0x6e8 | stack - 0x708 | stack - 0xac8 | x22 | x24 | x25
  unsigned long v40; // x10 | x11 | x12 | x27 | x9
  long v41; // stack - 0xf70 | x8
  unsigned long v42; // stack - 0xf68
  char v43; // stack - 0xf00 | w8
  unsigned long v44; // stack - 0xef8
  unsigned long v45; // stack - 0xed8 | x8
  unsigned int v46; // stack - 0xac7 | stack - 0xad0 | w8
  undefined3 v47; // stack - 0xacc
  void *v48; // stack - 0x700 | stack - 0xac0 | x20 | x21 | x22 | x8 | x9
  unsigned char v49; // stack - 0x6e0 | stack - 0x700 | w19 | w21
  undefined7 v50; // stack - 0x568 | stack - 0x6f7
  char v51; // stack - 0x561 | stack - 0x6f0
  undefined7 v52; // stack - 0x560 | stack - 0x6ef
  char (*v53)[16]; // d0 | stack - 0x6e8 | x24 | x9
  unsigned long v54; // d0 | stack - 0x6d8
  unsigned long v55; // q0 | stack - 0x6d0
  char v56; // stack - 0x5f0 | w24
  unsigned long v57; // d0 | stack - 0x5ef
  unsigned long v58; // q0 | stack - 0x5e7
  char v59; // stack - 0x441 | stack - 0x5d0
  char v60 [15]; // stack - 0x5cf
  unsigned long v61; // d0 | stack - 0x5c0
  unsigned long v62; // q0 | stack - 0x5b8
  unsigned long v63; // d1 | stack - 0x5b0
  unsigned long v64; // q1 | stack - 0x5a8
  unsigned long v65; // stack - 0x5a0 | x8
  unsigned long v66; // d0 | stack - 0x598
  unsigned long v67; // q0 | stack - 0x590
  unsigned long v68; // d1 | stack - 0x588
  unsigned long v69; // q1 | stack - 0x580
  unsigned long v70; // stack - 0x578 | x9
  undefined7 v71; // stack - 0x568
  char v72; // stack - 0x561
  undefined7 v73; // stack - 0x560
  char v74; // stack - 0x459
  undefined7 v75; // stack - 0x458
  unsigned char v76; // stack - 0x451 | stack - 0x700
  unsigned int v77; // stack - 0x450 | w8 | w9
  undefined3 v78; // stack - 0x44c
  unsigned long v79; // d1 | stack - 0x449
  char v80; // stack - 0x441 | stack - 0x6f0
  undefined7 v81; // stack - 0x440 | stack - 0x6ef
  char (*v82)[16]; // stack - 0x439 | stack - 0x6e8 | x9
  unsigned int v83; // stack - 0x78 | stack - 0xac7 | w8
  undefined3 v84; // stack - 0x74
  
  v31 = a1[0x80];
  if (v31 != '\x01') { // branch-flip
    if (v31 != '\x03') { // branch-flip
      if ((v31 != '\x05') || ((*(long *)&a1[0x81] != *(long *)*a2 || *(long *)&a1[0x89] != *(long *)&(*a2)[8]) || *(int *)&a1[0x91] != *(int *)a2[1])) {
label_10618427c:
        *a0 = 0;
        return;
      }
      v37 = 0;
      v3 = 1;
    }
    else {
      if ((*(long *)&a1[0x81] != *(long *)*a2 || *(long *)&a1[0x89] != *(long *)&(*a2)[8]) || *(int *)&a1[0x91] != *(int *)a2[1]) goto label_10618427c;
      v3 = 0;
      v37 = 0;
    }
  }
  else {
    if ((*(long *)&a1[0x81] != *(long *)*a2 || *(long *)&a1[0x89] != *(long *)&(*a2)[8]) || *(int *)&a1[0x91] != *(int *)a2[1]) goto label_10618427c;
    v3 = 0;
    v37 = 1;
  }
  __RNvMsw_NtCs3D23YHuNlAj_7deltadb3gitNtB5_7BlobOid12digest_bytes(&v9,((unsigned long *)a3)[1],((unsigned long *)a3)[2]);
  if ((v9 != *(char (**)[16])*a2 || v48 != *(void **)&(*a2)[8]) || v18[0] != *(int *)a2[1]) {
    v48 = __RNvXsq_NtCs3D23YHuNlAj_7deltadb3gitNtB5_9CommitOidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v9 = a2;
    *(unsigned long *)&a0[4] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943a37f,&v9);
label_106184280:
    *(char *)a0 = 1;
    return;
  }
  __RNvYNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint29HistoryCheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedB6_(&v9,((unsigned long *)a3)[1],((unsigned long *)a3)[2]);
  v11 = v48;
  v19 = v9;
  if (v9 == (char (*)[16])0xfffffffffffffffe) {
    *(void **)&a0[4] = v48;
    goto label_106184280;
  }
  memcpy(&v15,v18,0x188);
  if (v3) {
    *(unsigned __int128 *)v6 = *a2;
    v76 = SUB161(*(unsigned __int128 *)v6,0xf);
    v75 = SUB167(*(unsigned __int128 *)v6,8);
    v74 = SUB161(*(unsigned __int128 *)v6,7);
    v27._0_7_ = SUB167(*(unsigned __int128 *)v6,0);
    v77 = *(unsigned int *)a2[1];
    if (v31 != '\x05') // branch-flip
      v33 = 0x10943a2f7;
    else {
      if (v19 != (char (*)[16])0xffffffffffffffff) {
        if (*a1 != '\x01') { // branch-flip
label_1061843cc:
          v20 = NULL;
          v49 = 1;
          v51 = 0;
          v50 = 0;
          v23 = 0;
          v25 = 0;
        }
        else {
          v34 = *(unsigned long *)&a1[0x28];
          v40 = *(unsigned long *)&a1[0x10];
          if (v34 <= 1)
            v40 = v34;
          if (!v40) goto label_1061843cc;
          v1 = (long *)*(long *)&a1[8];
          if (v34 <= 1)
            v1 = (long *)&a1[8];
          v49 = *(unsigned char *)&v1[1];
          if (v49 == 2) goto label_1061843cc;
          v39 = (char (*)[16])*v1;
          v21 = *(unsigned long *)((long)v1 + 9);
          v71 = SUB87(*(unsigned long *)((long)v1 + 0x11),0);
          v73 = (undefined7)((unsigned long)v1[3] >> 8);
          v72 = (char)v1[3];
          if (v40 - 1) {
            v40 = v40 - 1 & 0x7ffffffffffffff;
            v36 = v49;
            do {
              v30 = &v1[4];
              v23 = (char)((unsigned long)v21 >> 0x38);
              v25 = SUB87(v21,0);
              v50 = v71;
              v52 = v73;
              v51 = v72;
              v53 = (char (*)[16])*v30;
              v7 = v53;
              v26 = v1[5];
              v54 = v1[6];
              v55 = v1[7];
              *(unsigned char *)&v26 = (unsigned char)v1[5];
              v8 = v26;
              if (v39 != v53) { // branch-flip
                v31 = v53 < v39;
                if (v39 < v53)
                  v31 = '\xff';
              }
              else {
                v31 = v36 - (unsigned char)v26;
                if (!v31) {
                  v34 = 0x10;
                  if (!(v36 & 1))
                    v34 = 0x14;
                  v28 = memcmp(&v25,(void *)((long)&v26 + 1),v34);
                  v31 = 0 < v28;
                  if (v28 <= -1)
                    v31 = '\xff';
                }
              }
              v2 = (char (*)[16])&v25;
              v49 = v36;
              if (v31 <= '\0') {
                v2 = (char (*)[16])((long)&v26 + 1);
                v39 = v7;
                v49 = v8;
                v36 = v8;
              }
              *(unsigned __int128 *)v6 = *v2;
              v72 = SUB161(*(unsigned __int128 *)v6,0xf);
              v71 = SUB167(*(unsigned __int128 *)v6,8);
              v21 = SUB168(*(unsigned __int128 *)v6,0);
              v33 = *(unsigned long *)((long)*v2 + 0xf);
              v73 = (undefined7)((unsigned long)v33 >> 8);
              v72 = (char)v33;
              v40 -= 1;
              v1 = v30;
            } while (v40);
            if (v36 == 2) goto label_1061843cc;
          }
          v50 = v71;
          v23 = (char)((unsigned long)v21 >> 0x38);
          v25 = SUB87(v21,0);
          v52 = v73;
          v51 = v72;
          v20 = v39;
        }
        __RINvMsb_NtCs3D23YHuNlAj_7deltadb13worktree_textNtB6_24WorktreeTextFileSnapshot19compose_sparse_textNtNtB8_7storage16StorageAllocatorEB8_(&v9,&v19,&v20,&a1[0x98]);
        v29 = v48;
        v39 = v9;
        if (v9 != (char (*)[16])0xffffffffffffffff) {
          memcpy(&v21,v18,0x108);
          if (*a1 != '\x01') { // branch-flip
            v56 = 0;
            v74 = (char)((unsigned long)*(unsigned long *)&a1[1] >> 0x38);
            v27._0_7_ = SUB87(*(unsigned long *)&a1[1],0);
            v76 = (unsigned long)*(unsigned long *)&a1[9] >> 0x38;
            v75 = SUB87(*(unsigned long *)&a1[9],0);
            v77 = *(unsigned int *)&a1[0x11];
          }
          else {
            v40 = *(unsigned long *)&a1[0x10];
            v4 = *(char **)&a1[8];
            if (*(unsigned long *)&a1[0x28] <= 1) {
              v40 = *(unsigned long *)&a1[0x28];
              v4 = &a1[8];
            }
            v53 = NULL;
            __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1y_8adapters6cloned6ClonedINtNtNtB1A_5slice4iter4IterBJ_EEEBN_(&v20,v4,&v4[v40 * 0x20]);
            v79 = CONCAT71(v50,v23);
            v75 = SUB87((unsigned long)v20 >> 8,0);
            v74 = SUB81(v20,0);
            v78 = SUB73(v25,4);
            v77 = (unsigned int)v25;
            v76 = v49;
            v81 = v52;
            v80 = v51;
            v82 = v53;
            v56 = 1;
          }
          v66 = *(unsigned long *)&a1[0x58];
          v67 = *(unsigned long *)&a1[0x60];
          v68 = *(unsigned long *)&a1[0x68];
          v69 = *(unsigned long *)&a1[0x70];
          v70 = *(unsigned long *)&a1[0x78];
          v61 = *(unsigned long *)&a1[0x30];
          v62 = *(unsigned long *)&a1[0x38];
          v63 = *(unsigned long *)&a1[0x40];
          v64 = *(unsigned long *)&a1[0x48];
          v65 = *(unsigned long *)&a1[0x50];
          v20 = v39;
          v25 = SUB87((unsigned long)v29 >> 8,0);
          v49 = (unsigned char)v29;
          memcpy(&v23,&v21,0x108);
          v57 = CONCAT17(v74,v27._0_7_);
          v58 = CONCAT17(v76,v75);
          memcpy(&v5[4],&v78,3);
          *(unsigned int *)v5 = v77;
          *(unsigned long *)&v5[7] = v79;
          memcpy(&v6[1],&v81,7);
          v6[0] = v80;
          *(unsigned long *)&v6[8] = (unsigned long)v82;
          v60._0_15_ = SUB1615(*(unsigned __int128 *)v6,1);
          v59 = v80;
          __RNvMsc_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_22CheckpointWorktreeFile20from_checkpoint_file(&v9,&v20);
          v31 = (char)v9;
          if ((char)v9 != '\x02') {
            v29 = v48;
            v84 = (undefined3)((unsigned long)v9 >> 0x28);
            v83 = *(unsigned int *)((char *)&v9 + 1);
            memcpy(v24,v18,0x3b0);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint22CheckpointWorktreeFileEBF_(a1);
            *a1 = v31;
            *(unsigned int *)&a1[1] = v83;
            *(unsigned int *)&a1[4] = CONCAT31(v84,((char *)&v83)[3]);
            *(void **)&a1[8] = v29;
            memcpy(&a1[0x10],v24,0x3b0);
            *a0 = 0x100;
            v30 = v13;
            v32 = &v15;
            v35 = &v17;
            v38 = &v11;
            if (v19 != (char (*)[16])0xffffffffffffffff) {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(&v19);
              if (v41)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v41 * 0x28,8);
              v30 = v12;
              v32 = &v14;
              v35 = &v16;
              v38 = &v10;
            }
            (**(void **)&(*v38)[0x20])(*v30,*v32,*v35);
            if (!v43)
              return;
            goto label_106184718;
          }
          v29 = v48;
        }
        goto label_1061845dc;
      }
      v33 = 0x10943a2b2;
    }
    v20 = (char (*)[16])v27;
    v25 = 0x105ecca;
    v49 = 0x30;
    v29 = (void *)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v33,&v20);
  }
  else {
    if (v37 == (v19 != (char (*)[16])0xffffffffffffffff)) {
      __RNvMsc_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_22CheckpointWorktreeFile20from_checkpoint_file(&v9,&v19);
      if ((char)v9 != '\x02') {
        v47 = (undefined3)((unsigned long)v9 >> 0x28);
        v46 = *(unsigned int *)((char *)&v9 + 1);
        memcpy(v22,v18,0x3b0);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint22CheckpointWorktreeFileEBF_(a1);
        *a1 = (char)v9;
        *(unsigned int *)&a1[1] = v46;
        *(unsigned int *)&a1[4] = CONCAT31(v47,((char *)&v46)[3]);
        *(void **)&a1[8] = v48;
        memcpy(&a1[0x10],v22,0x3b0);
        *a0 = 0x100;
        return;
      }
      *(void **)&a0[4] = v48;
      *(char *)a0 = 1;
      return;
    }
    v48 = __RNvXsq_NtCs3D23YHuNlAj_7deltadb3gitNtB5_9CommitOidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v9 = a2;
    v29 = (void *)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943a333,&v9);
  }
label_1061845dc:
  *(void **)&a0[4] = v29;
  *(char *)a0 = 1;
  v30 = v13;
  v32 = &v15;
  v35 = &v17;
  v38 = &v11;
  if (v19 != (char (*)[16])0xffffffffffffffff) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index21FragmentIndexSnapshotNtNtBG_5delta7DeltaIdEEBG_(&v19);
    if (v41)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v41 * 0x28,8);
    v30 = v12;
    v32 = &v14;
    v35 = &v16;
    v38 = &v10;
  }
  (**(void **)&(*v38)[0x20])(*v30,*v32,*v35);
  if (!v43)
    return;
label_106184718:
  if (v45 > 1) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v45 << 5,8);
    return;
  }
  return;
}
