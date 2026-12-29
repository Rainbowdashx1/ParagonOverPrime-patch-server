// Requested: 143a67785
// Entry: 143a67721
// End: 143a677b9
// Status: ok

undefined8 FUN_143a67721(longlong param_1)

{
  int iVar1;
  longlong lVar2;
  char cVar3;
  longlong lVar4;
  longlong unaff_RBX;
  undefined1 auStackX_20 [8];
  int in_stack_00000038;
  undefined8 in_stack_00000040;
  
  if ((param_1 != 0) && (lVar4 = func_0x000143a0ed70(), lVar4 != 0)) {
    if ((*(int *)(unaff_RBX + 0x5f8) != 0) && (0 < *(int *)(unaff_RBX + 0x5f8) + -1)) {
      FUN_143a26af0(auStackX_20,lVar4 + 0xd0,*(undefined8 *)(unaff_RBX + 0x5f0),
                    *(undefined1 *)(unaff_RBX + 0x5e9));
      if (in_stack_00000040._4_4_ != 0) {
        cVar3 = FUN_143a3f330(auStackX_20,&UNK_145459850);
        if (cVar3 != '\0') {
          FUN_140e7ca00(auStackX_20);
          return 2;
        }
        if ((in_stack_00000038 != 0) && (0 < in_stack_00000038 + -1)) {
          FUN_140e7ca00(auStackX_20);
          return 3;
        }
      }
      FUN_140e7ca00(auStackX_20);
      return 0;
    }
    lVar2 = *(longlong *)(lVar4 + 0x1a0);
    if ((lVar2 != 0) && (*(int *)(lVar2 + 100) != 0)) {
      cVar3 = FUN_143a3f330(lVar2 + 0x40,&UNK_145459850);
      if (cVar3 != '\0') {
        return 2;
      }
      iVar1 = *(int *)(*(longlong *)(lVar4 + 0x1a0) + 0x58);
      if ((iVar1 != 0) && (0 < iVar1 + -1)) {
        return 3;
      }
    }
  }
  return 0;
}

