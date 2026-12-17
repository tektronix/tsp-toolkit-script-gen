import { Component, HostListener, OnInit, OnDestroy } from '@angular/core';
import { WebSocketService } from './websocket.service';
import { Subscription } from 'rxjs';
import { ServerData } from './model/serverData';
import { SweepConfig } from './model/sweep_data/sweepConfig';
import { SweepModel } from './model/sweep_data/sweepModel';
import { IpcData } from './model/ipcData';
import { MainSweepComponent } from './components/main-sweep/main-sweep.component';
import { EmptyConfigComponent } from './components/empty-config/empty-config.component';
import { BannerDisplayComponent } from './components/main-sweep/banner-display/banner-display.component';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { MatIconModule } from '@angular/material/icon';
import { BrowserModule } from '@angular/platform-browser';
import { StatusService } from './services/status.service';
import { StatusMsg } from './model/sweep_data/statusMsg';
import { StatusType } from './model/interface';


declare const acquireVsCodeApi: unknown;
// eslint-disable-next-line @typescript-eslint/no-empty-function
export const vscode = typeof acquireVsCodeApi === 'function' ? acquireVsCodeApi() : { postMessage: () => {} };

@Component({
  selector: 'app-root',
  standalone: true,
  imports: [
    FormsModule,
    BrowserModule,
    CommonModule,
    MatIconModule,
    MainSweepComponent,
    EmptyConfigComponent,
    BannerDisplayComponent
],
  templateUrl: './app.component.html',
  styleUrl: './app.component.scss',
})
export class AppComponent implements OnInit, OnDestroy {
  title = 'script-gen-ui';
  private wsSubscription: Subscription | undefined;
  parsedData: ServerData | undefined;
  sweepModel: SweepModel | undefined;
  sweepConfig: SweepConfig | undefined;
  isMainSweepVisible = false;
  isGeneratedScriptOpen = false;

  constructor(private webSocketService: WebSocketService, private statusService: StatusService) {}

  // Handle both host replies here; separate window:message handlers caused Save As replies to be dropped.
  @HostListener('window:message', ['$event'])
  onHostMessage(event: MessageEvent<unknown>): void {
    const data = event.data;
    if (typeof data !== 'object' || data === null) {
      return;
    }

    const message = data as {
      command?: unknown;
      path?: unknown;
      isOpen?: unknown;
    };

    // Handle the file path returned by the VS Code Save As dialog.
    // Forward the selected path to the backend so the generated script can be saved.
    if (
      message.command === 'save_as_target' &&
      typeof message.path === 'string' &&
      message.path
    ) {
      this.webSocketService.send(JSON.stringify(new IpcData({
        request_type: 'save_as_generated_script',
        additional_info: message.path,
        json_value: '{}',
      })));
    } else if (
      // Handle the script editor state returned by the VS Code extension.
      // Update the UI state only when the host explicitly confirms whether
      // the generated script editor tab is open
      message.command === 'script_editor_state' &&
      typeof message.isOpen === 'boolean'
    ) {
      // Only a host-confirmed button-owned tab activates the UI highlight.
      this.isGeneratedScriptOpen = message.isOpen;
    }
  }

  ngOnInit() {
    this.webSocketService.connect();
    // Restore only the host's button-owned tab state, not whether the file is open elsewhere.
    vscode.postMessage({ command: 'get_script_editor_state', payload: '' });

    this.wsSubscription = this.webSocketService.getMessages().subscribe(
      (message) => {
        this.processServerData(message);
      },
      (error) => {
        console.error('WebSocket error:', error);
      },
      () => {
        console.log('WebSocket connection closed');
      }
    );
  }

  processServerData(message: string): void {
    const loadingStatus = this.statusService.add(new StatusMsg({ message: "Loading data...", status_type: StatusType.Info, time_stamp: Date.now().toString() }));
    try {
      // Parse the message as an IpcData object
      const ipcData: IpcData = JSON.parse(message);

      // Handle based on the request_type
      if (
        ipcData.request_type === 'initial_response' ||
        ipcData.request_type === 'evaluated_response' ||
        ipcData.request_type === 'reset_response'
      )
      {
        if (ipcData.request_type === 'initial_response') {
          vscode.postMessage({ command: 'create_new_session' , payload: message});
        }
        else if (ipcData.request_type === 'reset_response') {
          vscode.postMessage({ command: 'get_initial_configuration' });
        }
        else {
        vscode.postMessage({ command: 'update_session' , payload: message});
        }
        // Parse the json_value as the SweepModel
        const data = JSON.parse(ipcData.json_value);
        if (data.sweep_model) {
          this.sweepModel = new SweepModel(data.sweep_model);
          this.sweepConfig = this.sweepModel.sweep_config;
          this.statusService.setConditions(this.sweepConfig.active_statuses);
          if (this.sweepConfig.status_msg) {
            this.statusService.add(
              this.sweepConfig.status_msg
            );
          } else {
            this.statusService.clear();
          }

          // Update visibility based on the device list
          if (this.sweepConfig.device_list.length > 0) {
            this.isMainSweepVisible = true;

          }
        } else {
          console.error('sweep_model property is missing in the data');
          this.statusService.setConditions([]);
          this.statusService.clear();
        }
      }

      else if (ipcData.request_type === 'open_script') {
        vscode.postMessage({ command: 'open_script' });
        const statusMsg = this.sweepConfig?.status_msg;
        if (statusMsg) {
          this.statusService.add(statusMsg);
        } else {
          this.statusService.clear();
        }
      }

      else if (ipcData.request_type === 'save_as_generated_script') {
        vscode.postMessage({ command: 'open_saved_script' , payload : ipcData.additional_info});
        this.statusService.clear();
      }

      else if (ipcData.request_type === 'script_generation_error') {
        const statusMsg = new StatusMsg(JSON.parse(ipcData.json_value));
        this.statusService.add(statusMsg);
      }

      else if (ipcData.request_type === 'empty_system_config_error') {
        // handle empty system config error
        console.log('Empty system config error received');
        this.statusService.setConditions([]);
        this.statusService.clear();
      } else {
        console.warn('Unhandled request_type:', ipcData.request_type);
        this.statusService.clear();
      }
    } catch (error) {
      console.log('Error parsing server data:', error);
      this.statusService.clear();
    } finally {
      this.statusService.remove(loadingStatus);
    }
  }

  ngOnDestroy(): void {
    this.wsSubscription?.unsubscribe();
    this.webSocketService.close();
  }
}
