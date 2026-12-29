// Entry: 143d8fac0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143d8fac0(longlong *param_1,longlong *param_2)

{
  int iVar1;
  ulonglong uVar2;
  byte bVar3;
  char cVar4;
  uint uVar5;
  undefined4 *puVar6;
  undefined8 uVar7;
  longlong lVar8;
  ulonglong *puVar9;
  longlong *plVar10;
  uint uVar11;
  longlong lVar12;
  longlong lVar13;
  ulonglong uStackX_10;
  undefined4 uStackX_18;
  undefined4 uStackX_1c;
  undefined4 uStack_68;
  undefined4 uStack_64;
  undefined8 uStack_60;
  undefined1 auStack_58 [8];
  longlong *plStack_50;
  ulonglong uStack_48;
  undefined4 uStack_40;
  undefined1 uStack_38;
  undefined8 uStack_30;
  undefined8 uStack_28;
  
  if (param_2 != (longlong *)0x0) {
    iVar1 = *(int *)((longlong)param_2 + 0xc);
    if (iVar1 < _DAT_1461958d4) {
      uVar11 = iVar1 >> 0x1f & 0xffff;
      uVar5 = iVar1 + uVar11;
      lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
              (longlong)(int)((uVar5 & 0xffff) - uVar11) * 0x18;
    }
    else {
      lVar8 = 0;
    }
    if ((*(uint *)(lVar8 + 8) >> 0x1d & 1) != 0) {
      return;
    }
  }
  FUN_143585030(param_1,param_2);
  if (param_1[0x4a] == 0) {
    return;
  }
  if (param_2 == (longlong *)0x0) {
    return;
  }
  if ((longlong *)param_1[0x5b] != (longlong *)0x0) {
    (**(code **)(*(longlong *)param_1[0x5b] + 0x408))();
  }
  if ((*(byte *)(param_1 + 0x5a) & 0x20) != 0) {
    puVar6 = (undefined4 *)FUN_141d84b80(&uStackX_10,0x140);
    uStackX_1c = 0;
    uStackX_18 = *puVar6;
    (**(code **)(*param_1 + 0x678))(param_1,uStackX_18);
  }
  if (param_1[0x60] == 0) {
    uVar7 = FUN_143d10bc0();
    lVar8 = (**(code **)(*param_2 + 0x620))(param_2,uVar7);
    if (lVar8 == 0) {
      puVar9 = (ulonglong *)FUN_141d7e0a0(&uStackX_10,&UNK_145662f40,1);
      uVar2 = *puVar9;
      bVar3 = func_0x000141d81700(uVar2 & 0xffffffff,0);
      if (((int)(uVar2 >> 0x20) == 0 & bVar3) != 0) {
        FUN_141f66ea0(param_2,&UNK_1444f7b60);
      }
      uVar7 = FUN_143d10bc0();
      FUN_141f63d70(auStack_58,uVar7);
      uStack_40 = 0;
      uStack_30 = 0;
      uStack_38 = 0;
      uStack_28 = 0;
      plStack_50 = param_2;
      uStack_48 = uVar2;
      lVar8 = FUN_141f7c930(auStack_58);
      FUN_1434dd7f0(lVar8);
    }
    param_1[0x60] = lVar8;
    if (lVar8 == 0) goto LAB_143d8fdc9;
  }
  plVar10 = (longlong *)FUN_141d7e0a0(&uStackX_10,&UNK_14567e700,1);
  lVar8 = *plVar10;
  lVar13 = *(longlong *)(param_1[0x60] + 0x110);
  lVar12 = (longlong)*(int *)(param_1[0x60] + 0x118) * 0x10 + lVar13;
  for (; lVar13 != lVar12; lVar13 = lVar13 + 0x10) {
    if ((*(longlong *)(lVar13 + 8) == lVar8) &&
       (plVar10 = (longlong *)FUN_141f8b650(lVar13), param_1 == plVar10)) goto LAB_143d8fdc9;
  }
  lVar13 = func_0x0001443f746c(&UNK_14567e740,&UNK_14457b294);
  lVar8 = 0;
  while (lVar13 != 0) {
    lVar12 = func_0x0001443f746c(lVar13 + 2,&UNK_14457b294);
    lVar8 = lVar13;
    lVar13 = lVar12;
  }
  FUN_141d7e0a0(&uStackX_10,lVar8 + 4,1);
  lVar8 = param_1[0x60];
  plVar10 = (longlong *)(lVar8 + 0x110);
  FUN_141f88ac0(&uStack_68,0);
  uStack_60 = 0;
  FUN_141f88ac0(&uStack_68,param_1);
  uStack_60 = uStackX_10;
  cVar4 = func_0x000141d81700(uStackX_10 & 0xffffffff,0);
  if ((uStack_60._4_4_ != 0 || cVar4 == '\0') &&
     (lVar13 = func_0x000141f8b2c0(&uStack_68), lVar13 != 0)) {
    func_0x000141f6db10(lVar13,uStack_60);
  }
  FUN_1415283a0(plVar10);
  iVar1 = *(int *)(lVar8 + 0x118);
  *(int *)(lVar8 + 0x118) = iVar1 + 1;
  if (*(int *)(lVar8 + 0x11c) < iVar1 + 1) {
    FUN_140813630(plVar10,iVar1);
  }
  puVar6 = (undefined4 *)(*plVar10 + (longlong)iVar1 * 0x10);
  *puVar6 = uStack_68;
  puVar6[1] = uStack_64;
  puVar6[2] = (undefined4)uStack_60;
  puVar6[3] = uStack_60._4_4_;
LAB_143d8fdc9:
  if ((param_1[0x5f] != 0) && (*(longlong *)(param_1[0x5f] + 0xc0) != 0)) {
    (**(code **)(*param_1 + 0x7d8))(param_1);
  }
  if (((*(byte *)(param_1 + 0x5a) & 1) != 0) && ((longlong *)param_1[0x5c] != (longlong *)0x0)) {
    (**(code **)(*(longlong *)param_1[0x5c] + 0x410))();
  }
  return;
}


