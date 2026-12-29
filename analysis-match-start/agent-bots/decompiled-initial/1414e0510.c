// Entry: 1414e0510
// Requested addresses: 1414e0510
// Status: ok

longlong FUN_1414e0510(longlong param_1,longlong *param_2,int param_3)

{
  short sVar1;
  short sVar2;
  int iVar3;
  longlong *plVar4;
  short *psVar5;
  longlong lVar6;
  longlong lVar7;
  longlong lVar8;
  bool bVar9;
  
  lVar6 = *(longlong *)(param_1 + 0x20);
  lVar7 = (longlong)*(int *)(param_1 + 0x28) * 0x38 + lVar6;
  do {
    if (lVar6 == lVar7) {
      if (*param_2 != 0) {
        FUN_141ca4720();
      }
      return 0;
    }
    plVar4 = (longlong *)FUN_141cc0d30(lVar6);
    iVar3 = (int)param_2[1];
    if (iVar3 == (int)plVar4[1]) {
      if (1 < iVar3) {
        psVar5 = (short *)*param_2;
        lVar8 = *plVar4 - (longlong)psVar5;
        do {
          sVar1 = *psVar5;
          sVar2 = *(short *)((longlong)psVar5 + lVar8);
          if (sVar1 != sVar2) break;
          psVar5 = psVar5 + 1;
        } while (sVar2 != 0);
        bVar9 = sVar1 == sVar2;
        goto LAB_1414e0586;
      }
LAB_1414e058d:
      if (*(int *)(lVar6 + 0x34) == param_3) {
        if (*param_2 != 0) {
          FUN_141ca4720();
        }
        return lVar6;
      }
    }
    else {
      bVar9 = iVar3 + (int)plVar4[1] == 1;
LAB_1414e0586:
      if (bVar9) goto LAB_1414e058d;
    }
    lVar6 = lVar6 + 0x38;
  } while( true );
}


