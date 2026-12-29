// Entry: 14155c1b0
// Requested addresses: 14155c1b0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_14155c1b0(longlong param_1,longlong *param_2,undefined1 param_3,char param_4)

{
  int iVar1;
  char cVar2;
  uint uVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  uint uVar8;
  undefined1 auStackX_8 [8];
  longlong *plStackX_10;
  undefined *puStack_28;
  undefined4 uStack_20;
  
  plStackX_10 = param_2;
  if (param_1 != 0) {
    iVar1 = *(int *)(param_1 + 0xc);
    if (iVar1 < _DAT_1461958d4) {
      uVar8 = iVar1 >> 0x1f & 0xffff;
      uVar3 = iVar1 + uVar8;
      lVar4 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
              (longlong)(int)((uVar3 & 0xffff) - uVar8) * 0x18;
    }
    else {
      lVar4 = 0;
    }
    if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) == 0) {
      lVar4 = FUN_1414e04a0(param_1);
      if (((*(char *)(lVar4 + 0x4b8) != '\0') && (cVar2 = func_0x000141a659f0(), cVar2 != '\0')) &&
         ((lVar4 = FUN_1414e04a0(param_1), *(char *)(lVar4 + 0x349) == '\0' || (param_4 == '\0'))))
      {
        lVar4 = FUN_1414e1050(param_1);
        FUN_1408076f0(lVar4 + 0xbe8);
        lVar4 = FUN_141534d60(param_1,1);
        if (lVar4 != 0) {
          if (*(longlong *)(lVar4 + 0x2a0) == 0) {
            puStack_28 = &UNK_141529c60;
            uStack_20 = 0;
            lVar5 = FUN_1414e1050(lVar4);
            puVar6 = (undefined8 *)FUN_141519b30(lVar5 + 0xbd0,auStackX_8,lVar4,&puStack_28);
            *(undefined8 *)(lVar4 + 0x2a0) = *puVar6;
          }
          FUN_140804c60(lVar4 + 0x288,param_2);
          *(undefined1 *)(lVar4 + 0x281) = param_3;
          cVar2 = FUN_141528480(lVar4,lVar4 + 0x288);
          if (cVar2 == '\0') {
            FUN_141529480(lVar4,0);
          }
        }
        lVar4 = FUN_14153d080(param_1);
        *(undefined1 *)(lVar4 + 0x234) = 1;
        if (*param_2 != 0) {
          FUN_141ca4720();
        }
        return 1;
      }
      goto LAB_14155c344;
    }
  }
  uVar7 = FUN_1414e04a0(param_1);
  FUN_1414e8c40(uVar7);
LAB_14155c344:
  if (*param_2 != 0) {
    FUN_141ca4720();
  }
  return 0;
}


