// Entry: 141a6e0c0
// Requested addresses: 141a6e0c0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a6e0c0(longlong *param_1,undefined8 param_2)

{
  uint uVar1;
  undefined4 uVar2;
  longlong lVar3;
  undefined8 uVar4;
  longlong lVar5;
  longlong lVar6;
  undefined8 *puVar7;
  uint uVar8;
  undefined2 *puVar9;
  longlong *plVar10;
  int iVar11;
  undefined2 **ppuStackX_18;
  undefined4 in_stack_ffffffffffffffa8;
  undefined2 uVar12;
  undefined2 *puStack_48;
  int iStack_40;
  undefined4 uStack_3c;
  longlong lStack_38;
  undefined8 uStack_30;
  
  uVar12 = (undefined2)((uint)in_stack_ffffffffffffffa8 >> 0x10);
  if (param_1 == (longlong *)0x0) {
    return;
  }
  lVar3 = FUN_141535fe0();
  plVar10 = *(longlong **)(lVar3 + 0x50);
  if (plVar10 != (longlong *)0x0) {
    lVar3 = FUN_141b91e90();
    if ((*(int *)(lVar3 + 0x38) <= *(int *)(plVar10[2] + 0x38)) &&
       (*(longlong *)(*(longlong *)(plVar10[2] + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8) ==
        lVar3 + 0x30)) {
      iVar11 = *(int *)((longlong)plVar10 + 0xc);
      if (iVar11 < _DAT_1461958d4) {
        uVar8 = iVar11 >> 0x1f & 0xffff;
        uVar1 = iVar11 + uVar8;
        lVar3 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar1 >> 0x10) * 8) +
                (longlong)(int)((uVar1 & 0xffff) - uVar8) * 0x18;
      }
      else {
        lVar3 = 0;
      }
      if ((*(uint *)(lVar3 + 8) >> 0x1d & 1) == 0) {
        FUN_141b95230(plVar10,param_2);
        if ((char)plVar10[0x4e] != '\0') {
          return;
        }
        *(undefined1 *)(plVar10 + 0x4e) = 1;
        goto LAB_141a6e373;
      }
    }
  }
  lStack_38 = 0;
  uStack_30 = 0;
  FUN_140813ba0(&lStack_38,0x4a);
  iVar11 = (int)uStack_30 + 0x4a;
  uStack_30 = CONCAT44(uStack_30._4_4_,iVar11);
  if (uStack_30._4_4_ < iVar11) {
    FUN_1408136b0(&lStack_38);
    iVar11 = (int)uStack_30;
  }
  lVar3 = lStack_38;
  FUN_1408b88b0(lStack_38,0x4a,&UNK_144be82a0,0x4a,CONCAT22(uVar12,0x3f));
  puStack_48 = (undefined2 *)0x0;
  iStack_40 = iVar11;
  if (iVar11 == 0) {
    uStack_3c = 0;
  }
  else {
    FUN_1408132f0(&puStack_48,iVar11,0);
    memcpy(puStack_48,lVar3,(longlong)iVar11 * 2);
  }
  ppuStackX_18 = &puStack_48;
  puVar9 = &DAT_1444f7a80;
  if (iStack_40 != 0) {
    puVar9 = puStack_48;
  }
  uVar4 = FUN_1431c7f80();
  lVar5 = FUN_141f7de10(uVar4,0,puVar9,0,0,0);
  plVar10 = (longlong *)0x0;
  if ((lVar5 != 0) && ((*(uint *)(lVar5 + 8) >> 4 & 1) == 0)) {
    lVar6 = (**(code **)(*param_1 + 0x160))(param_1);
    if ((lVar6 != 0) &&
       (plVar10 = (longlong *)FUN_14314c420(lVar6,lVar5,0), plVar10 != (longlong *)0x0)) {
      lVar5 = FUN_1431c7f80();
      if ((*(int *)(lVar5 + 0x38) <= *(int *)(plVar10[2] + 0x38)) &&
         (*(longlong *)(*(longlong *)(plVar10[2] + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8) ==
          lVar5 + 0x30)) goto LAB_141a6e2bb;
    }
    plVar10 = (longlong *)0x0;
  }
LAB_141a6e2bb:
  if (puStack_48 != (undefined2 *)0x0) {
    FUN_141ca4720();
  }
  if (plVar10 == (longlong *)0x0) {
LAB_141a6e2f2:
    plVar10 = (longlong *)0x0;
  }
  else {
    lVar5 = FUN_141b91e90();
    if ((*(int *)(plVar10[2] + 0x38) < *(int *)(lVar5 + 0x38)) ||
       (*(longlong *)(*(longlong *)(plVar10[2] + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8) !=
        lVar5 + 0x30)) goto LAB_141a6e2f2;
  }
  if (lVar3 != 0) {
    FUN_141ca4720(lVar3);
  }
  if (plVar10 == (longlong *)0x0) {
    return;
  }
  iVar11 = *(int *)((longlong)plVar10 + 0xc);
  if (iVar11 < _DAT_1461958d4) {
    uVar8 = iVar11 >> 0x1f & 0xffff;
    uVar1 = iVar11 + uVar8;
    lVar3 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar1 >> 0x10) * 8) +
            (longlong)(int)((uVar1 & 0xffff) - uVar8) * 0x18;
  }
  else {
    lVar3 = 0;
  }
  if ((*(uint *)(lVar3 + 8) >> 0x1d & 1) != 0) {
    return;
  }
  (**(code **)(*plVar10 + 0x280))(plVar10,4);
  FUN_141b95230(plVar10,param_2);
  lVar3 = FUN_141535fe0(param_1);
  *(longlong **)(lVar3 + 0x50) = plVar10;
LAB_141a6e373:
  puVar7 = (undefined8 *)FUN_141d7df70(&ppuStackX_18,&UNK_144bedddc,1);
  uVar2 = FUN_141a594e0(param_1,*puVar7,100,0);
  func_0x00014313b830(plVar10,uVar2);
  return;
}


