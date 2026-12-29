// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::subagents::describe_agent_profiles_in_tool_definitions
// Address: 0x10329fef4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsjRfj4QlNGuc_5tools9subagents43describe_agent_profiles_in_tool_definitions(void *a0,long a1,void *a2)
{
  long v1; // stack - 0x198 | x25
  long v2; // stack - 0x1a0 | x23 | x27
  char *v3; // stack - 0x108 | x25
  undefined8 v4; // stack - 0x100 | x25 | x26
  undefined8 v5; // stack - 0xf8 | x27
  void *v6; // stack - 0xb8 | x22
  char **v7; // stack - 0xb0 | x23
  char v8 [16]; // q0 | q1 | stack - 0x170 | stack - 0xc0 | x1
  char *v9; // stack - 0x108 | x25 | x8
  long v10; // stack - 0xc0 | x1 | x19
  char *v11; // stack - 0x120 | x8 | x9
  long v12; // stack - 0x188 | x20 | x8
  char v13 [16]; // q0 | stack - 0x100 | stack - 0x188 | x1 | x25 | x26 | x27
  bool v14; // tmpzr | zr
  long v15; // stack - 0x178 | x0 | x21
  long *v16; // stack - 0x190 | x0 | x24 | x8
  char *v17; // stack - 0x180 | x0 | x22
  unsigned int *v18; // x0
  long v19; // stack - 0x188 | stack - 0xc0 | x19 | x20 | x8
  long v20; // stack - 0x1a0 | x23 | x27
  char *v21; // stack - 0x180 | x0 | x22 | x8
  long v22; // stack - 0x178 | x21 | x8
  char v23 [16]; // q0 | stack - 0x160
  void *v24; // d0 | stack - 0x150 | stack - 0x98
  unsigned long v25; // q0 | stack - 0x148 | stack - 0x90
  unsigned long v26; // d1 | stack - 0x140
  unsigned long v27; // q1 | stack - 0x138 | stack - 0x80
  unsigned long v28; // stack - 0x130 | stack - 0x78 | x8
  char *v29; // stack - 0x118 | x0 | x9
  unsigned long v30; // stack - 0x110
  long v31; // stack - 0x178 | stack - 0xf0 | x8
  void *v32; // stack - 0xa8 | stack - 0xb8 | x22 | x9
  char **v33; // stack - 0x160 | stack - 0xa0 | stack - 0xb0 | x23 | x8
  void *v34; // stack - 0xa8 | stack - 0xb8 | x9
  char *v35; // stack - 0xa0 | x20
  void *v36; // d0 | stack - 0x98 | x10
  unsigned long v37; // q0 | stack - 0x90
  unsigned short v38; // stack - 0x88
  undefined6 v39; // stack - 0x86
  unsigned long v40; // q1 | stack - 0x80
  unsigned long v41; // stack - 0x78 | x8
  
  if (!a1)
    return;
  a1 *= 0x78;
  v16 = &((long *)a0)[6];
  while( true ) {
    if (v16[-4] != 0xf) { // branch-flip
      if ((v16[-4] == 0xe) && (*(long *)v16[-5] == 0x75735f6e77617073 && *(long *)(v16[-5] + 6) == 0x746e656761627573)) {
label_10329ffac:
        if (*v16 == -1)
          return;
        v15 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into("propertiesprofileWhich kind of subagent to start. Choose by what the work is, not by model:\nsharedworkerdescription",10,v16);
        if (!v15)
          return;
        v16 = (long *)__RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into("profileWhich kind of subagent to start. Choose by what the work is, not by model:\nsharedworkerdescription",7,v15);
        if (!v16)
          return;
        if (*v16 <= -1)
          return;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v17 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4b,1);
        if (!v17) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x4b);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb); // return-dupe
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *(unsigned long *)&v17[0x20] = *(unsigned long *)&s_107e8ab85[0xfd];
        *(unsigned long *)&v17[0x28] = *(unsigned long *)&s_107e8ab85[0x105];
        *(unsigned long *)&v17[0x30] = *(unsigned long *)&s_107e8ab85[0x10d];
        *(unsigned long *)&v17[0x38] = CONCAT53(s_107e8ab85._280_5_,s_107e8ab85._277_3_);
        *(unsigned long *)&v17[0x3b] = CONCAT35(s_107e8ab85._285_3_,s_107e8ab85._280_5_);
        *(unsigned long *)&v17[0x43] = *(unsigned long *)&s_107e8ab85[0x120];
        *(unsigned long *)v17 = *(unsigned long *)&s_107e8ab85[0xdd];
        *(unsigned long *)&v17[8] = *(unsigned long *)&s_107e8ab85[0xe5];
        *(char (*)[16])&v17[0x10] = *(unsigned __int128 *)&s_107e8ab85[0xed];
        v12 = 0x4b;
        v21 = v17;
        v1 = ((long *)a2)[1];
        v2 = ((long *)a2)[2] * 0xf0;
        v15 = 0x4b;
        v22 = 0x4b;
        v19 = 0x4b;
        if (!((long *)a2)[2]) goto label_1032a01e4;
        v19 = v1 + 0xc0;
        v15 = 0x4b;
        v20 = v2;
        goto label_1032a008c;
      }
    }
    else if (*(long *)v16[-5] == 0x75735f6e77617073 && *(long *)(v16[-5] + 7) == 0x6461657268746275) goto label_10329ffac;
    v16 = &v16[0xf];
    a1 -= 0x78;
    if (!a1)
      return;
  }
label_1032a008c:
  do {
    v33 = *(char ***)(v19 + -0xa0);
    v32 = *(void **)(v19 + -0x98);
    v36 = (long)((long)v33 + (long)v32);
    v10 = 0;
    v37 = 0;
    v38 = 1;
    v34 = v32;
    v35 = (char *)v33;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCsjRfj4QlNGuc_5tools(&v9,&v10);
    v4 = *(unsigned long *)v13;
    __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECsjRfj4QlNGuc_5tools(&v10,*(unsigned long *)v13,*(unsigned long *)&v13[8],0x107e8a7df,1);
    *(unsigned long *)&v8[8] = (unsigned long)v32;
    *(unsigned long *)v8 = v10;
    *(unsigned long *)v23 = (unsigned long)v33;
    if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,(long)v9 << 4,8);
    v14 = *(char *)(v19 + 0x14) == '\0';
    v11 = "isolatedtask";
    if (v14)
      v11 = "sharedworkerdescription";
    v29 = (char *)0x8;
    if (v14)
      v29 = (char *)0x6;
    v33 = &v11;
    v32 = __RNvXs_CshTRkAf01xzq_14agent_profilesNtB4_14AgentProfileIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
    v36 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v10 = v19;
    v35 = v8;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v9,0x1093aa677,&v10);
    v3 = v9;
    v4 = *(unsigned long *)v13;
    v5 = *(unsigned long *)&v13[8];
    if ((unsigned long)*(unsigned long *)&v13[8] <= (unsigned long)(v12 - v15)) { // branch-flip
      if (*(unsigned long *)&v13[8]) goto label_1032a0178;
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&v12,v15,*(unsigned long *)&v13[8],1,1);
      v15 = v22;
      v17 = v21;
label_1032a0178:
      memcpy(&v17[v15],(void *)v4,v5);
    }
    v15 += v5;
    v22 = v15;
    if (v3)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3,1);
    if (*(unsigned long *)v8)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v8[8],*(unsigned long *)v8,1);
    v19 += 0xf0;
    v20 -= 0xf0;
  } while (v20);
  v19 = v12;
label_1032a01e4:
  *(unsigned long *)&v8[8] = 6;
  *(unsigned long *)v8 = 0x107e8acb3;
  v9 = v8;
  *(unsigned long *)v13 = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v10,0x1093aa692,&v9);
  v7 = v33;
  v6 = v32;
  if (v33 <= (char **)(v19 - v15)) { // branch-flip
    if (!v33) goto label_1032a0244;
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsjRfj4QlNGuc_5tools(&v12,v15,v33,1,1);
    v15 = v22;
  }
  memcpy(&v21[v15],v6,(unsigned long)v7);
label_1032a0244:
  v22 = v15 + (long)v7;
  if (v10)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v10,1);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v17 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1);
  if (v17) { // branch-flip
    v17[7] = 't';
    v17[8] = 'i';
    v17[9] = 'o';
    v17[10] = 'n';
    *(unsigned long *)v17 = *(unsigned long *)&s_107e8ab85[0x134];
    v11 = (char *)0xb;
    v29 = v17;
    v30 = 0xb;
    *(unsigned long *)&v13[8] = (unsigned long)v21;
    *(unsigned long *)v13 = v12;
    v31 = v22;
    v9 = (char *)0x8000000000000003;
    __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsjRfj4QlNGuc_5tools(&v10,v16,&v11,&v9);
    v26 = CONCAT62(v39,v38);
    v24 = v36;
    v25 = v37;
    v27 = v40;
    v28 = v41;
    *(unsigned long *)&v8[8] = (unsigned long)v33;
    *(unsigned long *)v8 = (unsigned long)v32;
    *(unsigned long *)&v23[8] = (unsigned long)v35;
    *(unsigned long *)v23 = (unsigned long)v34;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECsjRfj4QlNGuc_5tools(v8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v18 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1);
    if (v18) {
      *v18 = 0x6d756e65;
      v11 = (char *)0x4;
      v29 = (char *)v18;
      v30 = 4;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtCsdUSM20XaA0S_8indexmap3map4iter6ValuesNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB3M_12AgentProfileENCNvNtCsjRfj4QlNGuc_5tools9subagents43describe_agent_profiles_in_tool_definitionss0_0EE9from_iterB4X_(v13,v1,v1 + v2);
      v9 = (char *)0x8000000000000004;
      __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsjRfj4QlNGuc_5tools(&v10,v16,&v11,&v9);
      v26 = CONCAT62(v39,v38);
      v24 = v36;
      v25 = v37;
      v27 = v40;
      v28 = v41;
      *(unsigned long *)&v8[8] = (unsigned long)v33;
      *(unsigned long *)v8 = (unsigned long)v32;
      *(unsigned long *)&v23[8] = (unsigned long)v35;
      *(unsigned long *)v23 = (unsigned long)v34;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECsjRfj4QlNGuc_5tools(v8);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
}
