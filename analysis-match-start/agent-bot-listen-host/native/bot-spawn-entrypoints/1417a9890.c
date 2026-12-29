// Entry: 1417a9890
// Status: ok

void FUN_1417a9890(longlong *param_1,longlong param_2)

{
  longlong *plVar1;
  int iVar2;
  longlong lVar3;
  longlong lVar4;
  undefined8 unaff_RSI;
  longlong *plVar5;
  uint uVar6;
  undefined1 auStackX_22 [6];
  longlong *plStack_18;
  longlong lStack_10;
  
  param_1[0x8a] = param_2;
  FUN_141797540();
  FUN_141af1320(param_1,param_2);
  lVar3 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar3 = *(longlong *)(lVar3 + 0x120);
  if (lVar3 != 0) {
    lVar4 = FUN_141ad0c00();
    if ((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8)
        == lVar4 + 0x30)) {
      plStack_18 = param_1;
      lStack_10 = param_2;
      FUN_140be68a0(*(longlong *)(lVar3 + 0x270) + 0x2a0,&plStack_18);
    }
  }
  lVar3 = FUN_1433994e0();
  if (lVar3 != 0) {
    lVar3 = FUN_1433994e0(param_1);
    plVar5 = *(longlong **)(lVar3 + 0x90);
    plVar1 = plVar5 + *(int *)(lVar3 + 0x98);
    for (; plVar5 != plVar1; plVar5 = plVar5 + 1) {
      lVar3 = *plVar5;
      FUN_141f88ac0(auStackX_22 + -0x12,param_1);
      if (*(int *)(lVar3 + 0x1378) != *(int *)(lVar3 + 0x13a4)) {
        uVar6 = (uint)((ulonglong)unaff_RSI >> 0x20);
        lVar4 = lVar3 + 0x13a8;
        if (*(longlong *)(lVar3 + 0x13b0) != 0) {
          lVar4 = *(longlong *)(lVar3 + 0x13b0);
        }
        iVar2 = *(int *)(lVar4 + ((longlong)(int)(uVar6 ^ (uint)unaff_RSI) &
                                 (longlong)*(int *)(lVar3 + 0x13b8) - 1U) * 4);
        if (iVar2 != -1) {
          lVar3 = *(longlong *)(lVar3 + 0x1370);
          do {
            lVar4 = (longlong)iVar2 * 0x18;
            if (((uint)*(undefined8 *)(lVar4 + lVar3) == (uint)unaff_RSI) &&
               ((uint)((ulonglong)*(undefined8 *)(lVar4 + lVar3) >> 0x20) == uVar6)) {
              if ((iVar2 != -1) && ((lVar4 + lVar3 != 0 && (*(longlong *)(lVar4 + lVar3 + 8) != 0)))
                 ) {
                FUN_14358db20();
              }
              break;
            }
            iVar2 = *(int *)(lVar4 + 0x10 + lVar3);
          } while (iVar2 != -1);
        }
      }
    }
  }
  return;
}


