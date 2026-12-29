// Entry: 14160f790
// Status: ok

void FUN_14160f790(longlong param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  longlong lVar1;
  longlong lVar2;
  longlong lVar3;
  longlong lVar4;
  longlong lVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  undefined8 unaff_R12;
  undefined8 unaff_R14;
  undefined8 unaff_R15;
  longlong *plVar9;
  longlong lStackX_8;
  
  lVar1 = FUN_141603d60();
  if (lVar1 != 0) {
    lVar2 = func_0x0001443f746c(&UNK_144ba66f0,&UNK_14457b294);
    lVar4 = 0;
    while (lVar5 = lVar2, lVar5 != 0) {
      lVar2 = func_0x0001443f746c(lVar5 + 2,&UNK_14457b294);
      lVar4 = lVar5;
    }
    FUN_141d7e0a0(&lStackX_8,lVar4 + 4,1);
    lVar5 = lStackX_8;
    plVar9 = (longlong *)(lVar1 + 0x658);
    lVar4 = *plVar9;
    iVar8 = *(int *)(lVar1 + 0x660);
    for (lVar2 = lVar4; lVar2 != (longlong)iVar8 * 0x10 + lVar4; lVar2 = lVar2 + 0x10) {
      if (((*(longlong *)(lVar2 + 8) == lVar5) && (param_1 != 0)) &&
         (lVar3 = FUN_141f8b650(lVar2), param_1 == lVar3)) {
        iVar8 = (int)(lVar2 - lVar4 >> 4);
        if (iVar8 != -1) {
          iVar7 = *(int *)(lVar1 + 0x660);
          iVar6 = (iVar7 - iVar8) + -1;
          if (0 < iVar6) {
            iVar6 = 1;
          }
          if (iVar6 != 0) {
            func_0x0001443f7454((longlong)iVar8 * 0x10 + *plVar9,
                                (longlong)(iVar7 - iVar6) * 0x10 + *plVar9,(longlong)iVar6 << 4);
            iVar7 = *(int *)(lVar1 + 0x660);
          }
          *(int *)(lVar1 + 0x660) = iVar7 + -1;
        }
        break;
      }
    }
    FUN_1415283a0(plVar9);
  }
  if (*(longlong *)(param_1 + 0x2e0) != 0) {
    FUN_141d7df70(&lStackX_8,&UNK_144b96ff8,1);
    FUN_143d97330(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba6298,1);
    FUN_143d97330(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba3718,1);
    FUN_143d97330(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba6758,1);
    FUN_143d97330(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba62a8,1);
    FUN_143d97330(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba36c0,1);
    FUN_143d97210(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba36d8,1);
    FUN_143d97210(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba36f0,1);
    FUN_143d97210(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba3700,1);
    FUN_143d97210(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba6270,1);
    FUN_143d96fb0(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba3728,1);
    FUN_143d96fb0(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0);
    FUN_141d7df70(&lStackX_8,&UNK_144ba6738,1);
    FUN_143d970d0(*(undefined8 *)(*(longlong *)(param_1 + 0x2e0) + 0xb8),&lStackX_8,0xb);
  }
  *(undefined4 *)(param_1 + 0x3a0) = 0;
  if (*(int *)(param_1 + 0x3a4) != 0) {
    FUN_140864850(param_1 + 0x398,0);
  }
  *(undefined4 *)(param_1 + 0x3b0) = 0;
  if (*(int *)(param_1 + 0x3b4) != 0) {
    FUN_140864850(param_1 + 0x3a8,0);
  }
  lVar1 = *(longlong *)(param_1 + 0x250);
  FUN_143585260();
  if (*(longlong **)(param_1 + 0x2d8) != (longlong *)0x0) {
    (**(code **)(**(longlong **)(param_1 + 0x2d8) + 0x410))();
  }
  if (((*(byte *)(param_1 + 0x2d0) & 2) != 0) &&
     (*(longlong **)(param_1 + 0x2e0) != (longlong *)0x0)) {
    (**(code **)(**(longlong **)(param_1 + 0x2e0) + 0x428))();
  }
  if ((*(longlong *)(param_1 + 0x300) != 0) &&
     (*(longlong *)(*(longlong *)(param_1 + 0x300) + 0xa0) == lVar1)) {
    lVar4 = func_0x0001443f746c(&UNK_14567e740,&UNK_14457b294);
    lVar1 = 0;
    while (lVar2 = lVar4, lVar2 != 0) {
      lVar4 = func_0x0001443f746c(lVar2 + 2,&UNK_14457b294);
      lVar1 = lVar2;
    }
    FUN_141d7e0a0(&lStackX_8,lVar1 + 4,1,param_4,unaff_R15,unaff_R14,unaff_R12);
    lVar1 = *(longlong *)(param_1 + 0x300);
    plVar9 = (longlong *)(lVar1 + 0x110);
    lVar4 = *plVar9;
    iVar8 = *(int *)(lVar1 + 0x118);
    for (lVar2 = lVar4; lVar2 != (longlong)iVar8 * 0x10 + lVar4; lVar2 = lVar2 + 0x10) {
      if ((*(longlong *)(lVar2 + 8) == lStackX_8) &&
         (lVar5 = FUN_141f8b650(lVar2), param_1 == lVar5)) {
        iVar8 = (int)(lVar2 - lVar4 >> 4);
        if (iVar8 != -1) {
          iVar7 = *(int *)(lVar1 + 0x118);
          iVar6 = (iVar7 - iVar8) + -1;
          if (0 < iVar6) {
            iVar6 = 1;
          }
          if (iVar6 != 0) {
            func_0x0001443f7454((longlong)iVar8 * 0x10 + *plVar9,
                                (longlong)(iVar7 - iVar6) * 0x10 + *plVar9,(longlong)iVar6 << 4);
            iVar7 = *(int *)(lVar1 + 0x118);
          }
          *(int *)(lVar1 + 0x118) = iVar7 + -1;
        }
        break;
      }
    }
    FUN_1415283a0(plVar9);
    *(undefined8 *)(param_1 + 0x300) = 0;
  }
  return;
}


