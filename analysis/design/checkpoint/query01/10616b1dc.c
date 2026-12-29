// Generated c pseudocode; not original source.
// Address: 0x10616b1dc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXsR_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB6_20CachedCheckpointBaseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(long *a0,unsigned long a1,char *a2) // return-dupe x3
{
  char v1; // w28
  int v2; // w23
  char v3 [16]; // d0 | q0 | stack - 0x127 | stack - 0x128 | stack - 0x1c0
  char *v4; // stack - 0x140 | x26
  char v5; // stack - 0x138 | w27
  char v6; // stack - 0x130 | w25
  unsigned int v7; // stack - 0x10c | stack - 0x9c | w23 | w9
  char v8; // stack - 0x110 | stack - 0xa0 | w8
  char v9 [16]; // stack - 0x198
  char v10 [4]; // q0 | stack - 0x10d | stack - 0x10f | stack - 0x110 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | w8 | w9 | x8
  char *v11; // stack - 0x140 | stack - 0x188 | w8 | x26
  char v12; // stack - 0x199 | tmpzr | w8 | zr
  char v13 [16]; // stack - 0x180
  char v14; // stack - 0x181 | w26
  char v15 [16]; // stack - 0x150
  char v16; // stack - 0x151 | w8
  char v17; // stack - 0x138 | w27
  char *v18; // stack - 0x108 | stack - 0xe0 | x8
  char *v19; // stack - 0xb8
  long v20; // x0
  unsigned long v21; // stack - 0xf8 | x0 | x20
  unsigned long v22; // x0 | x20 | x24
  long v23; // q0 | stack - 0x1b8
  unsigned int v24; // stack - 0x13f | stack - 0x188 | w8
  undefined3 v25; // stack - 0x184
  unsigned long v26; // d0 | stack - 0x170
  undefined7 v27; // stack - 0x12f | stack - 0x168
  char v28; // stack - 0x128 | stack - 0x161
  undefined7 v29; // stack - 0x127 | stack - 0x160
  undefined7 v30; // stack - 0x137
  char v31; // stack - 0x130 | w25
  undefined7 v32; // stack - 0x12f
  char v33; // stack - 0x128
  undefined7 v34; // stack - 0x127
  long v35; // stack - 0x120 | stack - 0x1b0 | x8
  unsigned long v36; // stack - 0x118 | x22
  unsigned short v37; // stack - 0x10f | stack - 0x9f | w9
  char v38; // stack - 0x10d | stack - 0x9d | w9
  unsigned int v39; // stack - 0x10c | stack - 0x9c | w23 | w9
  char *v40; // stack - 0x108 | stack - 0x98 | x10 | x8
  char *v41; // stack - 0x140 | stack - 0xf8 | x20 | x26
  char v42 [16]; // q1 | stack - 0xf0
  unsigned long v43; // stack - 0xd0
  char v44 [16]; // q1 | stack - 0xc8 | stack - 0xf0
  unsigned long v45; // stack - 0xb0
  char *v46; // stack - 0x108 | stack - 0xa8 | x8
  char v47 [12]; // stack - 0x10c | stack - 0x9c | w23 | w9
  char *v48; // stack - 0x98
  char v49 [16]; // stack - 0xd8
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v8);
  if (v8 != '\xff') {
    v10[3] = v38;
    *(unsigned short *)&v10[1] = v37;
    v47 = SUB1612(*(unsigned __int128 *)v10,4);
    v10[0] = v8;
    v47 = v39;
    v48 = (void *)v40;
    v20 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v10);
    goto label_10616b5c8;
  }
  v7 = v39;
  if (!v39) {
    v20 = __RNCINvXsL_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB8_23CheckpointBuildIdentityNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0Ba_();
    goto label_10616b5c8;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v10 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v9,v10,0);
  }
  v12 = v1 == '\x01';
  __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v11,a1,&v12);
  if ((char)v11 != '\x01') { // branch-flip
    v6 = v31;
    v25 = (undefined3)((unsigned long)v11 >> 0x28);
    v24 = *(unsigned int *)((char *)&v11 + 1);
    if (v7 == 1) {
      v20 = __RNCINvXsL_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB8_23CheckpointBuildIdentityNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0Ba_();
      goto label_10616b5c8;
    }
    v22 = CONCAT71(v30,v17);
    if (v1) {
      *(unsigned __int128 *)v10 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v13,v10,1);
    }
    v14 = v1 != '\0';
    __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v11,a1,&v14);
    v5 = v17;
    v4 = v11;
    if (v17 == '\x02') {
      v18 = (char *)0x1091c4e1c;
      v49 = CONCAT88(v43,0x1a);
      *(char ***)v10 = &v18;
      v48 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x10942dccd,v10);
      v41 = v11;
      *(unsigned long *)v10 = (char **)0xffffffffffffffff;
      v21 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,v10);
      v22 = 0x10942fe46;
      goto label_10616b538;
    }
    v26 = CONCAT17(v31,v30);
    v27 = v32;
    v29 = v34;
    v28 = v33;
    if (v7 < 3) {
      v20 = __RNCINvXs1Y_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_29HistoryCheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0Bb_();
      goto label_10616b5c8;
    }
    if (v1) {
      *(unsigned __int128 *)v10 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v15,v10,2);
    }
    v16 = v1 != '\0';
    __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v8,a1,&v16);
    if (CONCAT44(v39,CONCAT13(v38,CONCAT21(v37,v8))) != 1) {
      memcpy(&v44,&v42,0x10);
      v18 = v40;
      __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtCsbBzRLphz2l6_8smallvec8SmallVecANtB6_12DeltaBatchIdj1_EEB8_(&v17,&v18);
      v3[8] = v33;
      *(unsigned long *)v3 = CONCAT71(v32,v31);
      memcpy(&v3[9],&v34,7);
      v2 = v7 - 3;
      while( true ) {
        if (!v2) {
          v23 = SUB168(*(unsigned __int128 *)v3,8);
          a0[7] = CONCAT71(v32,v31);
          a0[8] = v23;
          a0[9] = v35;
          a0[10] = v36;
          *(unsigned int *)&a0[4] = v24;
          ((char *)&v24)[3] = (char)((unsigned int)v24 >> 0x18);
          *(unsigned int *)((long)a0 + 0x23) = CONCAT31(v25,((char *)&v24)[3]);
          *(unsigned long *)((long)a0 + 9) = v26;
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v28,v27);
          a0[3] = CONCAT71(v29,v28);
          *a0 = (long)v4;
          *(char *)&a0[1] = v5;
          *(unsigned long *)((long)a0 + 0x27) = v22;
          ((char *)a0)[0x2f] = v6;
          a0[6] = CONCAT71(v30,v17);
          return;
        }
        v20 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
        if (v20) break;
        v2 -= 1;
      }
      *a0 = v20;
      *(char *)&a0[1] = 2;
      if (v36 <= 1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v30,v17),v36 << 5,8);
      return;
    }
    v19 = "failed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid";
    v45 = 0x24;
    v46 = v40;
    *(unsigned long *)v10 = (char **)0xffffffffffffffff;
    v22 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(&v19,v10);
    v18 = "deltadb::history_checkpoint::CachedCheckpointBasedeltadb::rope::ChunkSummarydeltadb::seal::SealedIntervalSummary<deltadb::delta::LocalDeltaId>deltadb::seal::SealedIntervalSummary<deltadb::delta::DeltaId>deltadb::file_tree::SetLineEndingsDeltadeltadb::history::dag::EpochVersiondeltadb::fragment_index::FragmentIndexSnapshot<deltadb::delta::DeltaId>";
    v49 = CONCAT88(v43,0x31);
    *(char ***)v10 = &v18;
    v48 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x1094330da,v10);
    v41 = (char *)v22;
  }
  else {
    v18 = "deltadb::history::HistoryIddeltadb::history_checkpoint::CheckpointScratchBufferdeltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId";
    v49 = CONCAT88(v43,0x1b);
    *(char ***)v10 = &v18;
    v48 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x10942dccd,v10);
    *(unsigned long *)v10 = (char **)0xffffffffffffffff;
    v41 = (char *)CONCAT71(v30,v17);
    v21 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,v10);
    v22 = 0x109432d14;
label_10616b538:
    *(unsigned long **)v10 = (unsigned long *)&v11;
    v48 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v30 = 0;
    v17 = '1';
    v11 = "deltadb::history_checkpoint::CachedCheckpointBasedeltadb::rope::ChunkSummarydeltadb::seal::SealedIntervalSummary<deltadb::delta::LocalDeltaId>deltadb::seal::SealedIntervalSummary<deltadb::delta::DeltaId>deltadb::file_tree::SetLineEndingsDeltadeltadb::history::dag::EpochVersiondeltadb::fragment_index::FragmentIndexSnapshot<deltadb::delta::DeltaId>";
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,v22,v10);
    v41 = (char *)v21;
  }
  *(unsigned long *)v10 = (char **)0xffffffffffffffff;
  v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,v10);
label_10616b5c8:
  *a0 = v20;
  *(char *)&a0[1] = 2;
  return;
}
