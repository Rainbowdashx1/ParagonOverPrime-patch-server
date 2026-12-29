// Requested: 1416187b0
// Entry: 1416187b0
// End: 141618a32
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

longlong FUN_1416187b0(longlong *param_1,longlong param_2,longlong param_3,longlong *param_4)

{
  int iVar1;
  uint uVar2;
  longlong lVar3;
  longlong lVar4;
  undefined8 uVar5;
  longlong lVar6;
  uint uVar7;
  undefined1 auStack_38 [24];
  undefined8 uStack_20;
  undefined8 uStack_18;
  undefined1 uStack_10;
  uint uStack_c;
  
  if (param_3 == 0) {
    return 0;
  }
  iVar1 = *(int *)(param_3 + 0xc);
  if (iVar1 < _DAT_1461958d4) {
    uVar7 = iVar1 >> 0x1f & 0xffff;
    uVar2 = iVar1 + uVar7;
    lVar3 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
            (longlong)(int)((uVar2 & 0xffff) - uVar7) * 0x18;
  }
  else {
    lVar3 = 0;
  }
  if ((*(uint *)(lVar3 + 8) >> 0x1d & 1) != 0) {
    return 0;
  }
  if (param_2 == 0) {
    return 0;
  }
  iVar1 = *(int *)(param_2 + 0xc);
  if (iVar1 < _DAT_1461958d4) {
    uVar7 = iVar1 >> 0x1f & 0xffff;
    uVar2 = iVar1 + uVar7;
    lVar3 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
            (longlong)(int)((uVar2 & 0xffff) - uVar7) * 0x18;
  }
  else {
    lVar3 = 0;
  }
  if ((*(uint *)(lVar3 + 8) >> 0x1d & 1) != 0) {
    return 0;
  }
  lVar3 = FUN_14361d790(param_1);
  if (lVar3 == 0) {
    return 0;
  }
  lVar4 = FUN_141ad2070();
  if (*(int *)(*(longlong *)(lVar3 + 0x10) + 0x38) < *(int *)(lVar4 + 0x38)) {
    return 0;
  }
  if (*(longlong *)
       (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) !=
      lVar4 + 0x30) {
    return 0;
  }
  uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar4 = func_0x000143a637b0(uVar5,0);
  if (lVar4 == 0) {
    return 0;
  }
  lVar6 = FUN_141b6f910();
  if (*(int *)(*(longlong *)(lVar4 + 0x10) + 0x38) < *(int *)(lVar6 + 0x38)) {
    return 0;
  }
  if (*(longlong *)
       (*(longlong *)(*(longlong *)(lVar4 + 0x10) + 0x30) + (longlong)*(int *)(lVar6 + 0x38) * 8) !=
      lVar6 + 0x30) {
    return 0;
  }
  if (param_4 == (longlong *)0x0) {
    return 0;
  }
  if (param_2 == 0) {
    return 0;
  }
  lVar6 = FUN_141acd920();
  if (*(int *)(*(longlong *)(param_2 + 0x10) + 0x38) < *(int *)(lVar6 + 0x38)) {
    return 0;
  }
  if (*(longlong *)
       (*(longlong *)(*(longlong *)(param_2 + 0x10) + 0x30) + (longlong)*(int *)(lVar6 + 0x38) * 8)
      != lVar6 + 0x30) {
    return 0;
  }
  func_0x000143a54c00(auStack_38);
  uStack_20 = func_0x00014126d210(lVar4);
  uStack_10 = 1;
  uStack_18 = FUN_143398d10(lVar4);
  uStack_c = uStack_c | 0x40;
  if ((*(longlong *)(lVar3 + 0x328) != 0) && (lVar4 = FUN_143e002e0(), lVar4 != 0)) {
    lVar3 = *(longlong *)(lVar3 + 0x328);
    if ((*(int *)(lVar4 + 0x38) <= *(int *)(lVar3 + 0x38)) &&
       (*(longlong *)(*(longlong *)(lVar3 + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8) ==
        lVar4 + 0x30)) goto LAB_141618992;
  }
  lVar3 = 0;
LAB_141618992:
  uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar3 = FUN_1436ebcb0(uVar5,lVar3,0,0,auStack_38);
  if (lVar3 == 0) {
    return 0;
  }
  if (*(longlong *)(param_2 + 600) != 0) {
    FUN_143595870();
  }
  (**(code **)(*param_4 + 0x450))(param_4,lVar3);
  uVar5 = func_0x00014126d210(lVar3);
  func_0x000140904630(param_4,uVar5);
  *(longlong **)(lVar3 + 0x228) = param_4;
  FUN_143585320(lVar3,param_2);
  func_0x0001438b2a10(param_4,1);
  return lVar3;
}

