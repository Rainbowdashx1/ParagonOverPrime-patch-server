// Entry: 14160fb50
// Status: ok

void FUN_14160fb50(longlong param_1)

{
  longlong lVar1;
  longlong lVar2;
  longlong lVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong lStackX_8;
  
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
    lVar2 = func_0x0001443f746c(&UNK_14567e740,&UNK_14457b294);
    lVar1 = 0;
    while (lVar7 = lVar2, lVar7 != 0) {
      lVar2 = func_0x0001443f746c(lVar7 + 2,&UNK_14457b294);
      lVar1 = lVar7;
    }
    FUN_141d7e0a0(&lStackX_8,lVar1 + 4,1);
    lVar1 = *(longlong *)(param_1 + 0x300);
    plVar8 = (longlong *)(lVar1 + 0x110);
    lVar2 = *plVar8;
    iVar6 = *(int *)(lVar1 + 0x118);
    for (lVar7 = lVar2; lVar7 != (longlong)iVar6 * 0x10 + lVar2; lVar7 = lVar7 + 0x10) {
      if ((*(longlong *)(lVar7 + 8) == lStackX_8) &&
         (lVar3 = FUN_141f8b650(lVar7), param_1 == lVar3)) {
        iVar6 = (int)(lVar7 - lVar2 >> 4);
        if (iVar6 != -1) {
          iVar5 = *(int *)(lVar1 + 0x118);
          iVar4 = (iVar5 - iVar6) + -1;
          if (0 < iVar4) {
            iVar4 = 1;
          }
          if (iVar4 != 0) {
            func_0x0001443f7454((longlong)iVar6 * 0x10 + *plVar8,
                                (longlong)(iVar5 - iVar4) * 0x10 + *plVar8,(longlong)iVar4 << 4);
            iVar5 = *(int *)(lVar1 + 0x118);
          }
          *(int *)(lVar1 + 0x118) = iVar5 + -1;
        }
        break;
      }
    }
    FUN_1415283a0(plVar8);
    *(undefined8 *)(param_1 + 0x300) = 0;
  }
  return;
}


