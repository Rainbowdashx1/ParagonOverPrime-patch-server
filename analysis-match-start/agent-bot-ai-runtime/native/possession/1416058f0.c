// Entry: 1416058f0
// Status: ok

void FUN_1416058f0(longlong *param_1)

{
  bool bVar1;
  char cVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  undefined8 uVar8;
  bool bVar9;
  longlong alStack_58 [2];
  undefined1 auStack_48 [16];
  longlong *plStack_38;
  undefined8 uStack_30;
  undefined1 uStack_20;
  uint uStack_1c;
  
  uStack_30 = 0x141605902;
  lVar4 = (**(code **)(*param_1 + 0x160))();
  if ((lVar4 != 0) && ((*(char *)(lVar4 + 0x10a) - 1U & 0xfd) == 0)) {
    uStack_30 = 0x14160591c;
    cVar2 = FUN_141768810(param_1);
    if (cVar2 != '\0') {
      return;
    }
  }
  bVar9 = false;
  iVar3 = FUN_14339d740();
  if (iVar3 == 3) {
    return;
  }
  lVar4 = (**(code **)(*param_1 + 0x160))(param_1);
  if (lVar4 == 0) {
    return;
  }
  lVar5 = *(longlong *)(lVar4 + 0x118);
  if (lVar5 == 0) {
    if (*(longlong *)(lVar4 + 0x120) == 0) {
      return;
    }
    lVar5 = FUN_14361d300();
    if (lVar5 == 0) {
      return;
    }
  }
  func_0x000143a54c00(auStack_48);
  plStack_38 = param_1;
  uStack_30 = func_0x00014126d210(param_1);
  uStack_1c = uStack_1c | 0x40;
  lVar7 = *(longlong *)(lVar5 + 0x248);
  uStack_20 = 1;
  if ((lVar7 == 0) || (lVar6 = FUN_143bb1ba0(), lVar6 == 0)) {
LAB_143582801:
    lVar7 = FUN_143bb1ba0();
    if (lVar7 != 0) goto LAB_14358280e;
LAB_143582832:
    lVar7 = 0;
  }
  else {
    if ((*(int *)(lVar7 + 0x38) < *(int *)(lVar6 + 0x38)) ||
       (*(longlong *)(*(longlong *)(lVar7 + 0x30) + (longlong)*(int *)(lVar6 + 0x38) * 8) !=
        lVar6 + 0x30)) goto LAB_143582801;
LAB_14358280e:
    lVar6 = FUN_143bb1ba0();
    if (lVar6 == 0) goto LAB_143582832;
    if ((*(int *)(lVar7 + 0x38) < *(int *)(lVar6 + 0x38)) ||
       (*(longlong *)(*(longlong *)(lVar7 + 0x30) + (longlong)*(int *)(lVar6 + 0x38) * 8) !=
        lVar6 + 0x30)) goto LAB_143582832;
  }
  lVar4 = FUN_1436ebcb0(lVar4,lVar7,0,0,auStack_48);
  param_1[0x45] = lVar4;
  if (lVar4 != 0) {
    lVar4 = FUN_1438a7d60(lVar4,alStack_58);
    bVar9 = true;
    if (*(int *)(lVar4 + 8) < 2) {
      bVar1 = true;
      goto LAB_14358287b;
    }
  }
  bVar1 = false;
LAB_14358287b:
  if ((bVar9) && (alStack_58[0] != 0)) {
    FUN_141ca4720();
  }
  if (bVar1) {
    lVar4 = *(longlong *)param_1[0x45];
    uVar8 = FUN_141cc0d30(lVar5 + 0x290);
    (**(code **)(lVar4 + 0x688))(param_1[0x45],uVar8);
  }
  return;
}


