// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::PreparedAgentRequest>::with_thread
// Address: 0x103563914; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest11with_thread(void *a0,unsigned long a1,unsigned long a2)
{
  char v1 [16]; // d0 | q0 | stack - 0x18c | stack - 0x190 | stack - 0x198 | stack - 0x90
  char *v2; // stack - 0x1a0 | stack - 0x298 | x20
  char v3 [16]; // q0 | stack - 0x1f0 | stack - 0x4b8 | stack - 0x90
  char *v4; // stack - 0x1a0 | x20 | x8 | x9
  char *v5; // stack - 0x538 | x8
  char v6 [16]; // d0 | q0 | stack - 0x170 | stack - 0x178 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x90
  char v7 [16]; // q0 | stack - 0x1f0 | stack - 0x4b8 | stack - 0x90 | x1 | x8
  char v8; // stack - 0x51
  unsigned long v9; // stack - 0x530
  unsigned long v10; // stack - 0x528
  unsigned long v11; // stack - 0x1e0 | stack - 0x4a8 | stack - 0x80 | x8
  long v12; // stack - 0x318 | x8
  char *v13; // stack - 0x1a0 | stack - 0x298 | x1 | x20
  unsigned long v14; // d0 | stack - 0x290 | stack - 0x90
  unsigned long v15; // q0 | stack - 0x288 | stack - 0x88
  char v16 [16]; // q0 | stack - 0x1f0 | stack - 0x4b8 | stack - 0x90
  unsigned long v17; // stack - 0x1e0 | stack - 0x4a8 | stack - 0x80 | x8
  char v18 [16]; // d1 | q1 | stack - 0x168 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x78 | stack - 0x80 | x8
  char v19 [16]; // q0 | stack - 0x158 | stack - 0x1b0 | stack - 0x70
  long v20; // stack - 0x198 | x8
  unsigned int v21; // stack - 0x190
  unsigned int v22; // stack - 0x18c
  unsigned long v23; // stack - 0x188
  unsigned long v24; // stack - 0x180
  unsigned long v25; // d0 | stack - 0x178 | stack - 0x1d0
  unsigned long v26; // q0 | stack - 0x170 | stack - 0x1c8
  char v27 [16]; // q1 | stack - 0x168
  char v28 [16]; // q0 | stack - 0x158
  unsigned long v29; // d1 | stack - 0x1c0 | stack - 0x80 | x8
  unsigned long v30; // q1 | stack - 0x1b8 | stack - 0x78
  char v31 [16]; // q0 | stack - 0x70
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&v4,a2);
  *(unsigned __int128 *)v1 = ZEXT816(1) << 0x40;
  v29 = 0;
  v5 = v1;
  v9 = 0x1096ec3a0;
  v10 = 0x60000020;
  if (!__RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v4,&v5)) {
    memcpy(&v6,&v1,0x10);
    *(unsigned long *)v18 = v29;
    __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest14with_thread_id(&v5,a1,v6);
    __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&v4,a2);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v1,a2);
    if (v4 != (char *)0xffffffffffffffff) { // branch-flip
      *(unsigned long *)&v6[8] = v26;
      *(unsigned long *)v6 = v25;
      memcpy(&v18,&v27,0x10);
      memcpy(&v19,&v28,0x10);
      if (v4 == (char *)0x3)
        (**(void **)(v20 + 0x20))(v24,CONCAT44(v22,v21),v23);
    }
    else {
      memcpy(&v6,&v1,0x10);
      *(unsigned long *)&v18[8] = v30;
      *(unsigned long *)v18 = v29;
      memcpy(&v19,&v31,0x10);
    }
    *(unsigned __int128 *)v1 = ZEXT816(1) << 0x40;
    v29 = 0;
    v21 = 0x60000020;
    v22 = 0;
    v4 = v1;
    v20 = 0x1096ec3a0;
    if (!__RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v6,&v4)) {
      memcpy(&v16,&v1,0x10);
      v17 = v29;
      if ((*(unsigned long *)v7 != -1) && (*(unsigned long *)v7))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v7[8],*(unsigned long *)v7,1);
      memcpy(&v7,&v16,0x10);
      memcpy(&v3,&v7,0x10);
      v11 = v17;
      if (v12 != 2) {
        *(unsigned long *)v7 = SUB168(*(unsigned __int128 *)v16,0);
        if (*(unsigned long *)v7 != -1) { // branch-flip
          memcpy(&v7,&v3,0x10);
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v4,v7);
          *(unsigned int *)&v1[8] = v21;
          *(unsigned long *)v1 = v20;
          *(unsigned int *)&v1[0xc] = v22;
          v2 = v4;
        }
        else {
          v2 = (char *)0xffffffffffffffff;
        }
        if ((v13 != (char *)0xffffffffffffffff) && (v13))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v13,1);
        v14 = *(unsigned long *)v1;
        v15 = *(unsigned long *)&v1[8];
        v13 = v2;
      }
      memcpy(a0,&v5,0x348);
      return;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrorOutputOther",0x37,&v8,0x1096ec2f0,0x1096ec3d0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
