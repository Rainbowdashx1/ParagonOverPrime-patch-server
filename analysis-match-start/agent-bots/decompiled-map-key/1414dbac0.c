// Entry: 1414dbac0
// Requested addresses: 1414dbac0
// Status: ok

undefined8 * FUN_1414dbac0(longlong param_1,undefined8 *param_2,int param_3,int param_4)

{
  int *piVar1;
  int iVar2;
  int *piVar3;
  undefined8 uVar4;
  longlong lVar5;
  longlong lVar6;
  
  lVar5 = *(longlong *)(*(longlong *)(param_1 + 0xb0) + 0x20);
  lVar6 = (longlong)*(int *)(*(longlong *)(param_1 + 0xb0) + 0x28) * 0x38 + lVar5;
  do {
    while( true ) {
      if (lVar5 == lVar6) {
        *param_2 = 0;
        param_2[1] = 0;
        FUN_140813ba0(param_2,0xd);
        iVar2 = *(int *)(param_2 + 1);
        *(int *)(param_2 + 1) = iVar2 + 0xd;
        if (*(int *)((longlong)param_2 + 0xc) < iVar2 + 0xd) {
          FUN_1408136b0(param_2);
        }
        FUN_141c6cfd0(*param_2,&UNK_144b7e768,0x1a);
        return param_2;
      }
      piVar3 = *(int **)(lVar5 + 0x20);
      piVar1 = piVar3 + *(int *)(lVar5 + 0x28);
      if (piVar3 != piVar1) break;
LAB_1414dbb28:
      lVar5 = lVar5 + 0x38;
    }
    do {
      if (*piVar3 == param_4) {
        if (((*(char *)(lVar5 + 0x31) == '\0') && (*(char *)(lVar5 + 0x30) != '\0')) &&
           (*(int *)(lVar5 + 0x34) == param_3)) {
          uVar4 = FUN_141cc0d30(lVar5);
          FUN_140805450(param_2,uVar4);
          return param_2;
        }
        goto LAB_1414dbb28;
      }
      piVar3 = piVar3 + 1;
    } while (piVar3 != piVar1);
    lVar5 = lVar5 + 0x38;
  } while( true );
}


