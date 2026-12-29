// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x10001a468

unsigned long __RNvCs40CL2fjZNU_5delta24validate_worktree_result(struct_7 *a0,unsigned long a1,long a2) // return-dupe x5
{
  switch(a1) { // branch-flip
    case 4:
      if (a0->field_0x0 == 0x7473696c && a2 == -0x7fffffffffffffff)
        return 0;
      break;
    case 5:
      if (a0->field_0x0 != 0x6e756f6d || *(char *)&a0->field_0x4 != 't') { // branch-flip
        if ((a0->field_0x0 == 0x6772656d && *(char *)&a0->field_0x4 == 'e') && (0 <= a2))
          return 0;
      }
      else if (a2 == -0x7ffffffffffffffe)
        return 0;
      break;
    case 6:
      if (a0->field_0x0 != 0x61657263 || a0->field_0x4 != 0x6574) { // branch-flip
        if ((a0->field_0x0 == 0x61747461 && a0->field_0x4 == 0x6863) && a2 == -0x7ffffffffffffffe)
          return 0;
      }
      else if (a2 == -0x8000000000000000)
        return 0;
      break;
    case 7:
      if ((a0->field_0x0 == 0x6f6d6e75 && *(int *)((long)&a0->field_0x0 + 3) == 0x746e756f) && a2 == -0x7ffffffffffffffd)
        return 0;
    
  }
  return __RNvCs40CL2fjZNU_5delta17unexpected_result("worktreecontractkeywordsquestionKEYWORDSQUESTIONMESSAGESREVISIONLOGIN_IDdatabaseDATABASEcode\r",8); // tail-call
}