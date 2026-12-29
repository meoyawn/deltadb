// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::formatted_runner_log_entry
// Address: 0x100c633a0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8hsSsqM5tuH_9delta_app26formatted_runner_log_entry(struct_27 *a0,char *a1,long a2) // return-dupe
{
  char *v1; // tmp
  char v2; // w4 | w6
  unsigned int v3; // w12
  long v4; // x26
  unsigned int v5; // stack - 0x108 | stack - 0xe0 | w8
  void *v6; // stack - 0xd8 | x27
  unsigned long v7; // stack - 0xd0
  unsigned int v8; // stack - 0xe8 | w8
  long v9; // d0 | stack - 0x100
  char v10; // tmpzr | zr
  char *v11; // stack - 0x70 | stack - 0xc8 | x0 | x1 | x11 | x14 | x16 | x17 | x2 | x28 | x3
  char *v12; // x0 | x17 | x5
  long v13; // x0 | x22
  char *v14; // stack - 0x80 | stack - 0xa8 | stack - 0xc8 | x1 | x11 | x14 | x15 | x17 | x2 | x28 | x3 | x8 | x9
  char *v15; // x13 | x3
  char *v16; // x3
  long v17; // stack - 0x110 | x16 | x4 | x8
  char *v18; // x8
  unsigned int v19; // w12 | w9
  char *v20; // x10
  char *v21; // stack - 0xa8 | stack - 0xc8 | x10 | x11 | x14 | x15 | x2 | x28 | x3 | x5
  char *v22; // stack - 0x70 | stack - 0xc8 | x1 | x11 | x14 | x16 | x17 | x2 | x28 | x3
  char *v23; // x21
  unsigned long v24; // x1 | x24
  unsigned __int128 v25; // x1:x0
  long v26; // q0 | stack - 0xf8
  long v27; // stack - 0xf0 | x8
  unsigned int v28; // stack - 0xe4
  unsigned int v29; // stack - 0x108 | stack - 0xe0 | w8
  unsigned int v30; // stack - 0xdc
  void *v31; // stack - 0xd8 | x25 | x27
  char *v32; // stack - 0x80 | stack - 0xa8 | stack - 0xb8 | stack - 0xc8 | x1 | x11 | x14 | x15 | x17 | x2 | x28 | x3 | x8 | x9
  char *v33; // stack - 0xb0 | stack - 0xc0 | x20
  char *v34; // stack - 0x80 | stack - 0xa8 | stack - 0xb8 | stack - 0xc8 | x1 | x11 | x14 | x15 | x17 | x2 | x28 | x3 | x8 | x9
  char *v35; // stack - 0xb0 | stack - 0xc0 | x12 | x20
  char *v36; // stack - 0xa8 | x2 | x8
  unsigned long v37; // stack - 0xa0
  unsigned short v38; // stack - 0x98
  undefined6 v39; // stack - 0x96
  long v40; // stack - 0x88 | x0 | x8
  char *v41; // stack - 0x80 | x1 | x2 | x28 | x9
  long v42; // stack - 0x78 | x13
  char *v43; // stack - 0x70 | x1
  
  if ((!a2) || (*a1 != '[')) goto label_100c637b0;
  v23 = (char *)(a2 - 1);
  a1 = &a1[1];
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(&v7,a1,v23,0x1078097e9,2);
  if (v7 & 1) {
    v21 = (char *)CONCAT62(v39,v38);
    v20 = &v43[-1];
    v14 = v36;
    if (v21 != (char *)0xffffffffffffffff) { // branch-flip
      v11 = &v36[(long)v20];
      if (v11 < v41) {
label_100c63480:
        if ((unsigned long)v35 >> ((unsigned char)v11[v40] & 0x3fUL) & 1) { // branch-flip
          v11 = v21;
          if (v21 <= v32)
            v11 = v32;
          v12 = &v11[v14 - v32];
          do {
            if (v43 <= v11) {
              v11 = v32;
              goto label_100c634d0;
            }
            v15 = &v11[v42];
            v22 = &(&v14[v40])[(long)v11];
            v11 = &v11[1];
            v12 = &v12[1];
          } while (*v15 == *v22);
          v21 = NULL;
          v14 = v12;
        }
        else {
          v21 = NULL;
          v14 = &v14[(long)v43];
        }
        goto label_100c63470;
      }
    }
    else {
      v21 = &v36[(long)v20];
      if (v21 < v41) {
        v11 = v32;
        if (v32 <= v43)
          v11 = v43;
        v12 = &v32[-1];
        if (v12 < v43) {
label_100c63558:
          if ((unsigned long)v35 >> ((unsigned char)v21[v40] & 0x3fUL) & 1) { // branch-flip
            v13 = -(long)v36;
            v14 = &v32[(long)v36];
            v17 = v11 - v32;
            v21 = &v32[v42];
            do {
              if (!v17) {
                v21 = v32;
                goto label_100c635a4;
              }
              v12 = &v21[1];
              v2 = *v21;
              v15 = &v14[v40];
              v13 -= 1;
              v14 = &v14[1];
              v17 -= 1;
              v21 = v12;
            } while (v2 == *v15);
            v36 = (char *)-v13;
          }
          else {
            v36 = &v36[(long)v43];
          }
          goto label_100c6354c;
        }
        do {
          if ((unsigned long)v35 >> ((unsigned char)v21[v40] & 0x3fUL) & 1) { // branch-flip
            v15 = &v32[v42];
            v21 = v14;
            v22 = v11;
            do {
              if (v32 == v22) {
                if (!v32) goto label_100c63688;
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,v43,0x109547d30); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              v16 = &v15[1];
              v2 = *v15;
              v1 = &(&v32[v40])[(long)v21];
              v21 = &v21[1];
              v22 = &v22[-1];
              v15 = v16;
            } while (v2 == *v1);
          }
          else {
            v21 = &v14[(long)v43];
          }
          v14 = v21;
          v21 = &v14[(long)v20];
        } while (v21 < v41);
      }
    }
    goto label_100c637b0;
  }
  if ((unsigned long)v34 & 0x10000) goto label_100c637b0;
  if (v32) { // branch-flip
    if (v41 <= v32) { // branch-flip
      v10 = 0;
      if (v32 == v41) goto label_100c635c8;
    }
    else {
      v10 = v32[v40] == '\xc0';
      if ('\xc0' <= v32[v40]) goto label_100c635c8;
    }
label_100c636f4:
    do {
      v25 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v40,v41,v32,v41,0x109553c50);
      v41 = SUB168(v25,8);
      v40 = SUB168(v25,0);
      v32 = v18;
label_100c63704:
      ;
    } while (!(bool)v10);
label_100c63708:
    v34 = v41;
    v14 = v41;
    if (v32 != v41) {
      v34 = v32;
      v14 = v32;
    }
  }
  else {
label_100c635c8:
    v14 = v32;
    if (v32 != v41) { // branch-flip
      v21 = &v32[v40];
      v19 = (unsigned char)*v21;
      if (*v21 <= '\xff') {
        if (0xe0 <= v19) { // branch-flip
          v3 = (unsigned char)v21[2] & 0x3f | ((unsigned char)v21[1] & 0x3f) << 6;
          if (0xf0 <= v19) // branch-flip
            v19 = (unsigned char)v21[3] & 0x3f | v3 << 6 | (v19 & 7) << 0x12;
          else {
            v19 = v3 | (v19 & 0x1f) << 0xc;
          }
        }
        else {
          v19 = (unsigned char)v21[1] & 0x3f | (v19 & 0x1f) << 6;
        }
      }
      v24 = (unsigned long)v34 & 1;
      v34 = v32;
      if (!v24) {
        if (0x80 <= v19) { // branch-flip
          if (0x800 <= v19) { // branch-flip
            v17 = 3;
            if (0x10000 <= v19)
              v17 = 4;
          }
          else {
            v17 = 2;
          }
        }
        else {
          v17 = 1;
        }
        v32 = &v32[v17];
        if (v32) {
          v10 = v32 == v41;
          if (v41 <= v32) goto label_100c63704;
          v10 = v32[v40] == '\xc0';
          if (v32[v40] <= '\xbf') goto label_100c636f4;
        }
        goto label_100c63708;
      }
    }
    else {
      v24 = (unsigned long)v34 & 1;
      v34 = v32;
      if (!v24) goto label_100c637b0;
    }
  }
label_100c63730:
  v36 = &a1[(long)v34];
  v7 = 0;
  v37 = 0;
  v38 = 1;
  v32 = v34;
  v33 = a1;
  v35 = a1;
  v25 = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs8hsSsqM5tuH_9delta_app(&v7);
  if ((SUB168(v25,0)) && (__RNvMs9_NtCs77YXHQgQ0SS_6chrono8datetimeINtB5_8DateTimeNtNtNtB7_6offset5fixed11FixedOffsetE18parse_from_rfc3339(&v8,SUB168(v25,0),SUB168(v25,8)), v8)) {
    v5 = v29;
    v17 = CONCAT44(v28,v8);
    if ((__RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs8hsSsqM5tuH_9delta_app(&v7)) && (v13 = __RNvXs0_CsclKHzy5pq0g_3logNtB5_5LevelNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(), v13)) {
      v25 = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs8hsSsqM5tuH_9delta_app(&v7);
      v24 = SUB168(v25,8);
      if ((SUB168(v25,0)) && (!__RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs8hsSsqM5tuH_9delta_app(&v7))) {
        __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8hsSsqM5tuH_9delta_app(&v8,v24,0,1,1);
        v4 = CONCAT44(v30,v29);
        if (CONCAT44(v28,v8) != 1) { // branch-flip
          v6 = v31;
          if (v24)
            memcpy(v31,SUB168(v25,0),v24);
          __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v9,v6,v24);
          if (v4)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v4,1);
          __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs8hsSsqM5tuH_9delta_app(&v8,v23 - v14,0,1,1);
          v24 = CONCAT44(v30,v29);
          if (!(v8 & 1)) {
            if (v23 != v14)
              memcpy(v31,&a1[(long)v14],v23 - v14);
            __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0->field_0x20,v31,v23 - v14);
            if (v24)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v24,1);
            a0->field_0x8 = v9;
            a0->field_0x10 = v26;
            a0->field_0x18 = v27;
            a0->field_0x38 = v17;
            a0->field_0x40 = v5;
            a0->field_0x0 = v13;
            return;
          }
        }
        else {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v4,v31);
        }
        v25 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v24,v31);
        v43 = SUB168(v25,8);
        v12 = SUB168(v25,0);
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,v43,0x109547d30);
      }
    }
  }
label_100c637b0:
  a0->field_0x0 = 0;
  return;
  while (v14 = &v21[v42 + -1], v12 = &(&v36[v40 + -1])[(long)v21], v21 = &v21[-1], *v14 == *v12) {
label_100c635a4:
    v14 = v36;
    if (!v21) goto label_100c63688;
  }
  v36 = &v36[(long)v34];
label_100c6354c:
  v21 = &v36[(long)v20];
  if (v41 <= v21) goto label_100c637b0;
  goto label_100c63558;
  while( true ) {
    if (v43 <= v12) {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v12,v43,0x109547d30);
    }
    v11 = v12;
    if (v12[v42] != (&v14[v40])[(long)v12]) break;
label_100c634d0:
    v12 = &v11[-1];
    if (v11 <= v21) goto label_100c63688;
  }
  v14 = &v14[(long)v34];
  v21 = &v43[-(long)v34];
label_100c63470:
  v11 = &v14[(long)v20];
  if (v41 <= v11) goto label_100c637b0;
  goto label_100c63480;
label_100c63688:
  v34 = v14;
  v14 = &v14[(long)v43];
  goto label_100c63730;
}
