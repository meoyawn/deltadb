// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::insert_composer_draft
// Address: 0x1051fb134; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsd3o7nXBhynO_6thread21insert_composer_draft(mut a0: *mut u8, mut a1: i64, mut a2: *mut [u8; 16], mut a3: *mut i64, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: u64) // return-dupe x3
{
  let mut v1: *mut i64; // stack - 0x10e0 | stack - 0x818 | x2 | x21
  let mut v2: u64; // stack - 0x920 | w8
  let mut v3: [i64; 14]; // stack - 0x10d0 | x8
  let mut v4: u64; // d0 | stack - 0x1f0
  let mut v5: u64; // d0 | stack - 0x1f0 | stack - 0x9a0
  let mut v6: i64; // tmp_ldxn | x8
  let mut v7: u64; // stack - 0x10d8 | stack - 0x810 | x23 | x3
  let mut v8: u64; // stack - 0x1060
  let mut v9: u64; // d0 | stack - 0xf40
  let mut v10: u64; // q0 | stack - 0xf38
  let mut v11: u64; // d1 | stack - 0xf30
  let mut v12: u64; // q1 | stack - 0xf28
  let mut v13: u64; // d0 | stack - 0xf20
  let mut v14: u64; // q0 | stack - 0xf18
  let mut v15: u64; // d1 | stack - 0xf10
  let mut v16: u64; // q1 | stack - 0xf08
  let mut v17: u64; // d0 | stack - 0xf00
  let mut v18: u64; // q0 | stack - 0xef8
  let mut v19: u64; // d1 | stack - 0xef0
  let mut v20: u64; // q1 | stack - 0xee8
  let mut v21: u64; // d0 | stack - 0xee0
  let mut v22: u64; // q0 | stack - 0xed8
  let mut v23: u64; // d1 | stack - 0xed0
  let mut v24: u64; // q1 | stack - 0xec8
  let mut v25: u64; // d0 | stack - 0xec0
  let mut v26: u64; // q0 | stack - 0xeb8
  let mut v27: u64; // d1 | stack - 0xeb0
  let mut v28: u64; // q1 | stack - 0xea8
  let mut v29: u64; // d0 | stack - 0xea0
  let mut v30: u64; // q0 | stack - 0xe98
  let mut v31: u64; // d1 | stack - 0xe90
  let mut v32: u64; // q1 | stack - 0xe88
  let mut v33: u64; // d0 | stack - 0xe80
  let mut v34: u64; // q0 | stack - 0xe78
  let mut v35: u64; // d1 | stack - 0xe70
  let mut v36: u64; // q1 | stack - 0xe68
  let mut v37: u64; // d0 | stack - 0xe60
  let mut v38: u64; // q0 | stack - 0xe58
  let mut v39: u64; // d1 | stack - 0xe50
  let mut v40: u64; // q1 | stack - 0xe48
  let mut v41: u64; // q0 | stack - 0x1e8 | stack - 0x998
  let mut v42: u64; // d1 | stack - 0x1e0 | stack - 0x990
  let mut v43: u64; // q1 | stack - 0x1d8 | stack - 0x988
  let mut v44: u64; // d0 | stack - 0x1d0 | stack - 0x980
  let mut v45: u64; // q0 | stack - 0x1c8 | stack - 0x978
  let mut v46: [u8; 16]; // q1 | stack - 0x1c0 | stack - 0x970
  let mut v47: u64; // d0 | stack - 0x1b0 | stack - 0x960
  let mut v48: u64; // q0 | stack - 0x1a8 | stack - 0x958
  let mut v49: u64; // d1 | stack - 0x1a0 | stack - 0x950
  let mut v50: u64; // q1 | stack - 0x198 | stack - 0x948
  let mut v51: u64; // d0 | stack - 0x190 | stack - 0x940
  let mut v52: u64; // q0 | stack - 0x188 | stack - 0x938
  let mut v53: u64; // d1 | stack - 0x180 | stack - 0x930
  let mut v54: u64; // q1 | stack - 0x178 | stack - 0x928
  let mut v55: u64; // d0 | stack - 0x918 | stack - 0xf40
  let mut v56: u64; // q0 | stack - 0x910 | stack - 0xf38
  let mut v57: u64; // d1 | stack - 0x908 | stack - 0xf30
  let mut v58: u64; // q1 | stack - 0x900 | stack - 0xf28
  let mut v59: u64; // d0 | stack - 0x8f8 | stack - 0xf20
  let mut v60: u64; // q0 | stack - 0x8f0 | stack - 0xf18
  let mut v61: u64; // d1 | stack - 0x8e8 | stack - 0xf10
  let mut v62: u64; // q1 | stack - 0x8e0 | stack - 0xf08
  let mut v63: u64; // d0 | stack - 0x8d8 | stack - 0xf00
  let mut v64: u64; // q0 | stack - 0x8d0 | stack - 0xef8
  let mut v65: u64; // d1 | stack - 0x8c8 | stack - 0xef0
  let mut v66: u64; // q1 | stack - 0x8c0 | stack - 0xee8
  let mut v67: u64; // d0 | stack - 0x8b8 | stack - 0xee0
  let mut v68: u64; // q0 | stack - 0x8b0 | stack - 0xed8
  let mut v69: u64; // d1 | stack - 0x8a8 | stack - 0xed0
  let mut v70: u64; // q1 | stack - 0x8a0 | stack - 0xec8
  let mut v71: u64; // d0 | stack - 0x898 | stack - 0xec0
  let mut v72: u64; // q0 | stack - 0x890 | stack - 0xeb8
  let mut v73: u64; // d1 | stack - 0x888 | stack - 0xeb0
  let mut v74: u64; // q1 | stack - 0x880 | stack - 0xea8
  let mut v75: u64; // d0 | stack - 0x878 | stack - 0xea0
  let mut v76: u64; // q0 | stack - 0x870 | stack - 0xe98
  let mut v77: u64; // d1 | stack - 0x868 | stack - 0xe90
  let mut v78: u64; // q1 | stack - 0x860 | stack - 0xe88
  let mut v79: u64; // d0 | stack - 0x858 | stack - 0xe80
  let mut v80: u64; // q0 | stack - 0x850 | stack - 0xe78
  let mut v81: u64; // d1 | stack - 0x848 | stack - 0xe70
  let mut v82: u64; // q1 | stack - 0x840 | stack - 0xe68
  let mut v83: u64; // d0 | stack - 0x838 | stack - 0xe60
  let mut v84: u64; // q0 | stack - 0x830 | stack - 0xe58
  let mut v85: u64; // d1 | stack - 0x828 | stack - 0xe50
  let mut v86: u64; // q1 | stack - 0x820 | stack - 0xe48
  let mut v87: *mut i64; // stack - 0x10e0 | stack - 0x818 | x2 | x21
  let mut v88: u64; // stack - 0x10d8 | stack - 0x810 | x23 | x3
  let mut v89: [u8; 13]; // stack - 0x808
  let mut v90: [u8; 3]; // stack - 0x7fb
  let mut v91: [u8; 5]; // stack - 0x7f8
  let mut v92: u64; // q0 | stack - 0x1e8
  let mut v93: u64; // d1 | stack - 0x1e0
  let mut v94: u64; // q1 | stack - 0x1d8
  let mut v95: u64; // d0 | stack - 0x1d0
  let mut v96: u64; // q0 | stack - 0x1c8
  let mut v97: [u8; 16]; // q1 | stack - 0x1c0
  let mut v98: u64; // d0 | stack - 0x1b0
  let mut v99: u64; // q0 | stack - 0x1a8
  let mut v100: u64; // d1 | stack - 0x1a0
  let mut v101: u64; // q1 | stack - 0x198
  let mut v102: u64; // d0 | stack - 0x190
  let mut v103: u64; // q0 | stack - 0x188
  let mut v104: u64; // d1 | stack - 0x180
  let mut v105: u64; // q1 | stack - 0x178
  
  v8 = 0;
  v1 = a3;
  v7 = a4;
  __RNvCsd3o7nXBhynO_6thread28insert_enclosed_message_text(&mut v2,a1,a5,a6,a7);
  if v2 as u8 != 0xff {
    memcpy(v3,&mut v2,0x290);
    memcpy(&mut v4,v3,400);
    v79 = v33;
    v80 = v34;
    v81 = v35;
    v82 = v36;
    v83 = v37;
    v84 = v38;
    v85 = v39;
    v86 = v40;
    v71 = v25;
    v72 = v26;
    v73 = v27;
    v74 = v28;
    v75 = v29;
    v76 = v30;
    v77 = v31;
    v78 = v32;
    v63 = v17;
    v64 = v18;
    v65 = v19;
    v66 = v20;
    v67 = v21;
    v68 = v22;
    v69 = v23;
    v70 = v24;
    v55 = v9;
    v56 = v10;
    v57 = v11;
    v58 = v12;
    v59 = v13;
    v60 = v14;
    v61 = v15;
    v62 = v16;
    v47 = v98;
    v48 = v99;
    v49 = v100;
    v50 = v101;
    v51 = v102;
    v52 = v103;
    v53 = v104;
    v54 = v105;
    v5 = v4;
    v41 = v92;
    v42 = v93;
    v43 = v94;
    v44 = v95;
    v45 = v96;
    v46._0_16_ = v97._0_16_;
    v91 = ((*((*a2 as i64 + 0xd) as *mut u64) as u64) >> 0x18) as [u8; 5];
    v90 = SUB163(*a2,0xd);
    v89._0_13_ = SUB1613(*a2,0);
    v2 = 0x1c;
    v87 = a3;
    v88 = a4;
    __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE6insertB1C_(v3,a1 + 0x50,&mut v5,&mut v2,a7);
    if v3[0] != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentEBF_(v3);
    }
    memcpy(a0,&mut v4,400);
    return;
  }
  *a0 = 0xff;
  if a3 == core::ptr::null_mut__ {
    return;
  }
  v6 = *a3;
  *a3 = v6 + -1;
  LORelease();
  if v6 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v1);
  return;
}
