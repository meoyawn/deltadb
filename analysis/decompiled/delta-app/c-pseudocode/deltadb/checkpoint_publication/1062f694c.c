// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::checkpoint_publication::CheckpointPublicationPhase>::from_sql
// Address: 0x1062f694c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs3D23YHuNlAj_7deltadb22checkpoint_publicationNtB4_26CheckpointPublicationPhase8from_sql(char *a0,unsigned long a1)
{
  unsigned long v1; // stack - 0x28 | x0
  unsigned long *v2; // stack - 0x20 | x10
  void *v3; // stack - 0x18
  
  switch(a1) { // branch-flip
    case 0:
      a0[1] = 0;
      *a0 = 0;
      return;
    default:
      v2 = &v1;
      v3 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
      v1 = a1;
      *(unsigned long *)&a0[8] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943d674,&v2);
      *a0 = 1;
      return;
    case 1:
      a0[1] = 1;
      *a0 = 0;
      return;
    case 2:
      a0[1] = 2;
      *a0 = 0;
      return;
    case 3:
      a0[1] = 3;
      *a0 = 0;
      return;
    case 4:
      a0[1] = 4;
      *a0 = 0;
      return;
    case 5:
      a0[1] = 5;
      *a0 = 0;
      return;
    
  }
}
