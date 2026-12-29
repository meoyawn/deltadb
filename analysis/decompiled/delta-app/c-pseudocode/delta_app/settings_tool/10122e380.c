// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::settings_tool::AgentSettings>::segments
// Address: 0x10122e380; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app13settings_toolNtB2_13AgentSettings8segments(unsigned long *a0,unsigned long a1,void *a2)
{
  unsigned long v1; // d0 | stack - 0x80
  unsigned long v2; // stack - 0x68
  unsigned __int128 v3; // x1:x0
  unsigned long *v4; // q0 | stack - 0x78 | x0
  long v5; // stack - 0x70 | x20 | x8
  unsigned long v6; // stack - 0x40 | stack - 0x50 | stack - 0x60 | x1
  unsigned long v7; // stack - 0x58 | x0
  unsigned long v8; // stack - 0x40 | stack - 0x50 | stack - 0x60 | x1
  unsigned long v9; // stack - 0x48
  unsigned long v10; // stack - 0x40 | stack - 0x50 | stack - 0x60 | x1
  unsigned long v11; // stack - 0x38
  char v12; // stack - 0x30
  unsigned short v13; // stack - 0x28
  
  v3 = (*((void **)a2)[5])(a1);
  v6 = SUB168(v3,8);
  v7 = SUB168(v3,0);
  v2 = 0;
  v9 = 0;
  v11 = 0x2e0000002e;
  v12 = 1;
  v13 = 1;
  v8 = v6;
  v10 = v6;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_INtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitcEE9from_iterCs8hsSsqM5tuH_9delta_app(&v1,&v2);
  if (v5) {
    if (v4[1] != 6) { // branch-flip
      if ((v4[1] != 8) || (*(long *)*v4 != 0x656c626174726f70)) goto label_10122e420;
    }
    else if (*(int *)*v4 != 0x6974616e || *(short *)&((int *)*v4)[1] != 0x6576) goto label_10122e420;
    memmove(v4,&v4[2],(v5 + -1) * 0x10);
    v5 -= 1;
  }
label_10122e420:
  *a0 = v1;
  a0[1] = (unsigned long)v4;
  a0[2] = v5;
  return;
}
