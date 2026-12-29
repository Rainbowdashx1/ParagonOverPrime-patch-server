// Entry: 143d95870
// Status: ok

undefined8 FUN_143d95870(longlong *param_1,longlong param_2)

{
  ulonglong uVar1;
  char cVar2;
  byte bVar3;
  undefined8 uVar4;
  longlong lVar5;
  ulonglong *puVar6;
  longlong lVar7;
  undefined1 auStackX_10 [8];
  undefined1 auStack_58 [8];
  longlong *plStack_50;
  ulonglong uStack_48;
  undefined4 uStack_40;
  undefined1 uStack_38;
  undefined8 uStack_30;
  undefined8 uStack_28;
  
  if (param_2 == 0) {
    return 0;
  }
  lVar7 = *(longlong *)(param_2 + 0x38);
  if (lVar7 != 0) {
    if (param_1[0x5f] != 0) {
      cVar2 = func_0x000143d8ce40(param_1[0x5f],lVar7);
      if (cVar2 != '\0') goto LAB_143d959be;
    }
    uVar4 = FUN_143e08790();
    lVar5 = (**(code **)(*param_1 + 0x620))(param_1,uVar4);
    param_1[0x5f] = lVar5;
    if (lVar5 == 0) {
      puVar6 = (ulonglong *)FUN_141d7e0a0(auStackX_10,&UNK_144f27680,1);
      uVar1 = *puVar6;
      bVar3 = func_0x000141d81700(uVar1 & 0xffffffff,0);
      if (((int)(uVar1 >> 0x20) == 0 & bVar3) != 0) {
        FUN_141f66ea0(param_1,&UNK_1444f7b60);
      }
      uVar4 = FUN_143e08790();
      FUN_141f63d70(auStack_58,uVar4);
      uStack_40 = 0;
      uStack_30 = 0;
      uStack_38 = 0;
      uStack_28 = 0;
      plStack_50 = param_1;
      uStack_48 = uVar1;
      lVar5 = FUN_141f7c930(auStack_58);
      param_1[0x5f] = lVar5;
      if (lVar5 != 0) {
        (**(code **)(*param_1 + 0x7d8))(param_1,lVar5,lVar7);
        FUN_1434dd7f0(param_1[0x5f]);
      }
    }
    else if ((*(longlong *)(lVar5 + 0xc0) == 0) || (*(longlong *)(lVar5 + 0xc0) != lVar7)) {
      (**(code **)(*param_1 + 0x7d8))(param_1,lVar5,lVar7);
    }
  }
LAB_143d959be:
  lVar7 = param_1[0x5c];
  if (lVar7 != 0) {
    lVar5 = FUN_143e07bf0();
    if ((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8)
        == lVar5 + 0x30)) goto LAB_143d95a83;
  }
  puVar6 = (ulonglong *)FUN_141d7e0a0(auStackX_10,&UNK_14567e7a0,1);
  uVar1 = *puVar6;
  bVar3 = func_0x000141d81700(uVar1 & 0xffffffff,0);
  if (((int)(uVar1 >> 0x20) == 0 & bVar3) != 0) {
    FUN_141f66ea0(param_1,&UNK_1444f7b60);
  }
  uVar4 = FUN_143e07bf0();
  FUN_141f63d70(auStack_58,uVar4);
  uStack_40 = 0;
  uStack_30 = 0;
  uStack_38 = 0;
  uStack_28 = 0;
  plStack_50 = param_1;
  uStack_48 = uVar1;
  lVar7 = FUN_141f7c930(auStack_58);
  FUN_1434dd7f0(lVar7);
LAB_143d95a83:
  param_1[0x5c] = lVar7;
  if (((*(int *)(lVar7 + 0x110) == 0) ||
      (*(longlong *)
        ((ulonglong)*(byte *)(*(longlong *)(lVar7 + 0x108) + 0x40) * 0x38 +
        *(longlong *)(lVar7 + 0x118)) != param_2)) || ((*(byte *)(lVar7 + 0x273) & 0x20) == 0)) {
    FUN_143d97b60(lVar7,0);
    *(byte *)(lVar7 + 0x1cc) = *(byte *)(lVar7 + 0x1cc) | 1;
    *(longlong *)(lVar7 + 0x1c0) = param_2;
    *(undefined4 *)(lVar7 + 0x1c8) = 1;
    FUN_143d920f0(lVar7);
  }
  return 1;
}


