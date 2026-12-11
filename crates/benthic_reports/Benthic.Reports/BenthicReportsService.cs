using System;  
using System.Runtime.InteropServices;  
using System.Text;  
using log4net;  
using Mono.Addins;  
using Nini.Config;  
using OpenMetaverse;  
using OpenSim.Framework;  
using OpenSim.Region.Framework.Interfaces;  
using OpenSim.Region.Framework.Scenes;  
  
[assembly: Addin("Benthic.Reports", "1.0")]  
[assembly: AddinDependency("OpenSim.Region.Framework", OpenSim.VersionInfo.VersionNumber)]  
  
namespace Benthic.Reports  
{  
    [Extension(Path = "/OpenSim/RegionModules", NodeName = "RegionModule", Id = "BenthicReportsModule")]  
    public class BenthicReportsModule : INonSharedRegionModule  
    {  
        private static readonly ILog Log = LogManager.GetLogger(typeof(BenthicReportsModule));  
  
        private Scene m_scene;  
        private IConfigSource m_config;  
  
        [DllImport("benthic_reports", CallingConvention = CallingConvention.Cdecl)]  
        private static extern int benthic_reports_init(byte[] path);  
  
        [DllImport("benthic_reports", CallingConvention = CallingConvention.Cdecl)]  
        private static extern int benthic_store_report(  
            byte[] reporter, byte[] abuser, byte[] region,  
            int category, byte[] summary, byte[] details);  
  
        private static byte[] Utf8(string v) => Encoding.UTF8.GetBytes((v ?? "") + '\0');  
  
        public string Name => "BenthicReportsModule";  
        public Type ReplaceableInterface => null;  
  
        public void Initialise(IConfigSource source)  
        {  
            m_config = source;  
            string path = source.Configs["BenthicReports"]  
                ?.GetString("DatabasePath", "") ?? "";  
            if (benthic_reports_init(Utf8(path)) != 0)  
                throw new Exception("Failed to initialize benthic reports");  
        }  
  
        public void AddRegion(Scene scene) { m_scene = scene; }  
  
        public void RegionLoaded(Scene scene)  
        {  
            m_scene.EventManager.OnNewClient += OnNewClient;  
        }  
  
        public void RemoveRegion(Scene scene)  
        {  
            m_scene.EventManager.OnNewClient -= OnNewClient;  
            m_scene = null;  
        }  
  
        public void Close() { }  
  
        private void OnNewClient(IClientAPI client)  
        {  
            client.OnUserReport += HandleUserReport;  
        }  
  
        private void HandleUserReport(IClientAPI client, string regionName,  
            UUID abuserID, byte category, byte checkflags, string details,  
            UUID objectID, Vector3 position, byte reportType,  
            UUID screenshotID, string summary, UUID reporter)  
        {  
            try  
            {  
                int rc = benthic_store_report(  
                    Utf8(reporter.ToString()), Utf8(abuserID.ToString()),  
                    Utf8(regionName), category, Utf8(summary), Utf8(details));  
                if (rc != 0)  
                    Log.Error($"[BENTHIC REPORTS] store_report returned {rc}");  
            }  
            catch (Exception e)  
            {  
                Log.Error("[BENTHIC REPORTS] report handling failed", e);  
            }  
        }  
    }  
}
