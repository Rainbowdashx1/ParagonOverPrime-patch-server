// Function: FUN_14188e6a0
// Entry: 14188e6a0
// Status: ok

void FUN_14188e6a0(longlong *param_1,longlong param_2,undefined8 param_3,char param_4)

{
  char cVar1;
  uint uVar2;
  int iVar3;
  longlong *plVar4;
  undefined8 *puVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong lVar8;
  uint uVar9;
  bool bVar10;
  undefined1 auStackX_10 [8];
  longlong alStack_28 [4];
  
  if (param_2 != 0) {
    iVar3 = *(int *)(param_2 + 0xc);
    if (iVar3 < iRam00000001461958d4) {
      uVar9 = iVar3 >> 0x1f & 0xffff;
      uVar2 = iVar3 + uVar9;
      lVar7 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
              (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
    }
    else {
      lVar7 = 0;
    }
    if ((((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) && (param_1[0x59] == param_2)) &&
       (param_4 != '\0')) {
      plVar4 = (longlong *)func_0x00014178f2a0(param_2,auStackX_10);
      if (*plVar4 != 0) {
        *(undefined1 *)(param_1 + 0xd3) = 1;
        cVar1 = FUN_141a5b520(param_1);
        if (((byte)(cVar1 - 0x32U) < 0x15) &&
           ((0x100401U >> ((byte)(cVar1 - 0x32U) & 0x1f) & 1) != 0)) {
          (**(code **)(*(longlong *)param_1[0x4f] + 0x280))((longlong *)param_1[0x4f],4);
          puVar5 = (undefined8 *)func_0x00014178f2a0(param_2,auStackX_10);
          uVar6 = func_0x0001414dc730(param_1);
          uVar6 = FUN_141503820(uVar6,alStack_28,*puVar5);
          (**(code **)(*(longlong *)param_1[0x4f] + 0x2d8))((longlong *)param_1[0x4f],uVar6);
          uVar6 = (**(code **)(*param_1 + 0x160))(param_1);
          lVar7 = func_0x000143a637b0(uVar6,0);
          if (lVar7 != 0) {
            lVar8 = FUN_141b6f910();
            if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar8 + 0x38) * 8) == lVar8 + 0x30)) {
              iVar3 = *(int *)(lVar7 + 0xc);
              if (iVar3 < iRam00000001461958d4) {
                uVar9 = iVar3 >> 0x1f & 0xffff;
                uVar2 = iVar3 + uVar9;
                lVar8 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
                        (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
              }
              else {
                lVar8 = 0;
              }
              if ((((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) &&
                  (cVar1 = func_0x0001415c8f40(lVar7), cVar1 != '\0')) &&
                 (plVar4 = (longlong *)param_1[0x51], plVar4 != (longlong *)0x0)) {
                iVar3 = *(int *)((longlong)plVar4 + 0xc);
                if (iVar3 < iRam00000001461958d4) {
                  uVar9 = iVar3 >> 0x1f & 0xffff;
                  uVar2 = iVar3 + uVar9;
                  lVar7 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
                          (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
                }
                else {
                  lVar7 = 0;
                }
                if (((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) && (param_1[0x52] != 0)) {
                  iVar3 = *(int *)(param_1[0x52] + 0xc);
                  if (iVar3 < iRam00000001461958d4) {
                    uVar9 = iVar3 >> 0x1f & 0xffff;
                    uVar2 = iVar3 + uVar9;
                    lVar7 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar2 >> 0x10) * 8)
                            + (longlong)(int)((uVar2 & 0xffff) - uVar9) * 0x18;
                  }
                  else {
                    lVar7 = 0;
                  }
                  if ((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) {
                    (**(code **)(*plVar4 + 0x280))(plVar4,4);
                    (**(code **)(*(longlong *)param_1[0x52] + 0x280))((longlong *)param_1[0x52],4);
                  }
                }
              }
            }
          }
          uVar6 = func_0x00014153d070(param_1);
          puVar5 = (undefined8 *)FUN_141534060(uVar6,alStack_28);
          iVar3 = *(int *)(puVar5 + 1);
          if (iVar3 == *(int *)(param_2 + 0x330)) {
            if (iVar3 < 2) {
              bVar10 = true;
            }
            else {
              iVar3 = func_0x000141c73aa0(*puVar5,*(undefined8 *)(param_2 + 0x328));
              bVar10 = iVar3 == 0;
            }
          }
          else {
            bVar10 = *(int *)(param_2 + 0x330) + iVar3 == 1;
          }
          if (alStack_28[0] != 0) {
            FUN_141ca4720();
          }
          if (bVar10) {
            lVar7 = param_1[0xf1];
          }
          else {
            lVar7 = param_1[0xf2];
          }
          FUN_14362ab80(param_1,lVar7,0x3f800000,0x3f800000,0,0,0,1);
          (**(code **)(*param_1 + 0x4b0))(param_1);
          cVar1 = FUN_141a65c80(param_1,5);
          if (((cVar1 != '\0') && ((*(byte *)(param_2 + 0x22a) & 8) != 0)) &&
             (*(char *)(param_2 + 0x5ed) != '\0')) {
            FUN_141899480(param_1[0x53]);
          }
          (**(code **)(*param_1 + 0x4a8))(param_1);
        }
      }
    }
  }
  return;
}


