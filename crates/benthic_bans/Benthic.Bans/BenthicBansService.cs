using System;
using System.Runtime.InteropServices;
using System.Text;
using log4net;
using Nini.Config;
using OpenSim.Services.Interfaces;

namespace Benthic.Bans;


/// <summary>
/// OpenSim service adapter for IbansService.
/// This is only a tiny wrapper for the rust implementation of the service.
/// </summary>
public sealed class BenthicBansService : IBansService
{
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]  
    private delegate void BenthicLogCallback(int level, IntPtr message);  
      
    [DllImport("benthic_bans", CallingConvention = CallingConvention.Cdecl)]  
    private static extern void benthic_bans_set_log_callback(BenthicLogCallback callback);  
      
    // Static field so the delegate isn't garbage-collected while Rust holds the pointer.  
    private static readonly BenthicLogCallback LogCallback = (level, ptr) =>  
    {  
        string message = Marshal.PtrToStringUTF8(ptr) ?? "";  
        if (level == 1)  
            Log.Error($"[benthic_bans] {message}");  
        else  
            Log.Info($"[benthic_bans] {message}");  
    };

    private static readonly ILog Log =
        LogManager.GetLogger(typeof(BenthicBansService));

    // Rust library inititalization entry point 
    [DllImport("benthic_bans", CallingConvention = CallingConvention.Cdecl)]
    private static extern int benthic_bans_init(byte[] path);

    // Rust ban lookup entry point 
    [DllImport("benthic_bans", CallingConvention = CallingConvention.Cdecl)]
    private static extern int benthic_is_banned(
        byte[] userId, byte[] ip, byte[] id0, byte[] origin);

    // Converts a C# string into a utf-8 byte array for passing to Rust 
    private static byte[] Utf8(string value) =>
        Encoding.UTF8.GetBytes(value + '\0');


    /// <summary>
    /// Initializes rust lib using the db path configured by the GateKeeperService section in the robust.ini 
    /// </summary>
    public BenthicBansService(IConfigSource config)  
    {  
        benthic_bans_set_log_callback(LogCallback);  
      
        string path = config.Configs["GatekeeperService"]  
            ?.GetString("BansDatabasePath", "") ?? "";  
      
        int rc = benthic_bans_init(Utf8(path));  
        if (string.IsNullOrWhiteSpace(path) || rc != 0)  
            throw new Exception($"Failed to initialize Benthic bans (init returned {rc}).");  
      
        Log.Info("Benthic bans initialized.");  
    }

    /// <summary>
    /// Checks if a hypergrid visitor is banned. 
    /// all checking is handled by Rust. 
    ///
    /// <param name="userID">Visitor's uuid</param>
    /// <param name="ip">Visitor's IP address</param>
    /// <param name="id0">Visitor's machine identity</param>
    /// <param name="origin">Visitor's home grid URL </param>
    /// <returns>True if banned or if the lookup fails; otherwise false.</returns>
    ///
    /// </summary> 
    public bool IsBanned(string userID, string ip, string id0, string origin)
    {
        try
        {
            // send the visitor info to Rst
            int result = benthic_is_banned(
                Utf8(userID), Utf8(ip), Utf8(id0), Utf8(origin));

            if (result < 0)
                Log.Error($"Benthic ban lookup failed: {result}");
            // return 0 for allowed, nonzero for banned or error
            return result != 0;
        }
        catch (Exception ex)
        {
            Log.Error("Benthic ban lookup failed.", ex);
            return true;
        }
    }
}
