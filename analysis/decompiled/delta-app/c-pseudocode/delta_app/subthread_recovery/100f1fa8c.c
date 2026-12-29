// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::subthread_recovery::owns_recovery_execution
// Address: 0x100f1fa8c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCs8hsSsqM5tuH_9delta_app18subthread_recovery23owns_recovery_execution(unsigned long a0) // return-dupe x3
{
  unsigned char v1 [8]; // stack - 0x228 | w8
  unsigned char v2; // stack - 0x45 | w9
  undefined6 v3; // stack - 0x220
  unsigned short v4; // stack - 0x21a
  char v5; // stack - 0x218
  undefined5 v6; // stack - 0x217
  unsigned short v7; // stack - 0x212
  unsigned long v8; // stack - 0x210 | x2
  undefined3 v9; // stack - 0x208
  undefined3 v10; // stack - 0x205
  unsigned short v11; // stack - 0x202
  undefined3 v12; // stack - 0x200
  unsigned char v13; // stack - 0x60 | w8
  long v14; // stack - 0x5f | x8 | x9
  unsigned int v15; // stack - 0x57
  unsigned int v16; // stack - 0x53
  int v17; // stack - 0x4f | w12
  long v18; // stack - 0x44 | x11 | x9
  long v19; // stack - 0x3c | x10 | x11
  int v20; // stack - 0x34 | w13
  
  __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(v1);
  if (2 <= (unsigned int)v1[0] - 1) { // branch-flip
    if (v1[0] != 5) {
      if (!v1[0])
        return __RNvNtCs9gzNNEMJy83_12delta_runner14agent_messages23has_pending_agent_input(a0);
      if (v1[0] != 7)
        return 0;
      (**(void **)(CONCAT26(v4,v3) + 0x20))(CONCAT26(v11,CONCAT33(v10,v9)),CONCAT26(v7,CONCAT51(v6,v5)),v8);
      return 0;
    }
    v15 = (unsigned int)((undefined6)v3 >> 0x10);
    v14 = CONCAT26((short)v3,SUB76(v1._1_7_,1));
    v13 = (unsigned char)v1._1_7_;
    v17 = (int)((undefined5)v6 >> 8);
    v16 = (unsigned int)CONCAT53(v6,CONCAT12(v5,v4));
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&v2,a0);
    if (v13 != v2)
      return 0;
  }
  else {
    v15 = CONCAT31(v9,(char)((unsigned long)v8 >> 0x38));
    v14 = CONCAT71((undefined7)v8,(char)((unsigned short)v7 >> 8));
    v13 = v7;
    v17 = (int)(CONCAT35(v12,CONCAT23(v11,v10)) >> 0x20);
    v16 = (unsigned int)CONCAT23(v11,v10);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&v2,a0);
    if (v13 != v2)
      return 0;
  }
  if (v13 & 1)
    return v14 == v18 && CONCAT44(v16,v15) == v19;
  return (v14 == v18 && CONCAT44(v16,v15) == v19) && v17 == v20;
}
